"""Exercise the real shared host against synthetic RFC 7662 responses on private loopback."""

import json
import os
import re
import runpy
import sqlite3
import ssl
import subprocess
import tempfile
import time
from contextlib import contextmanager
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from threading import Thread
from urllib.error import HTTPError
from urllib.parse import parse_qs, urlencode, urlsplit
from urllib.request import Request

smoke = runpy.run_path(str(Path(__file__).with_name("smoke-local.py")))
issuer = "https://broker.example"
resource = "https://library.example:9443"
member = dict(active=True, token_type="Bearer", token_use="access", sub="alex", tenant="north",
              principal="delegated_user", membership="member", client_id="reader", aud=resource,
              iss=issuer, scope="index:read live:read live:write index:refresh",
              groups=["science"], groups_complete=True)
claims = {
    "member": member, "other": dict(member, sub="pat", groups=[]),
    "overage": dict(member, groups_overage=True), "malformed": dict(member, groups=["science", 2]),
    "missing": dict(member, groups=None), "limited": dict(member, scope="index:read"),
    "wrong-group": dict(member, tenant="south"),
    "expired": dict(member, exp=1), "wrong-tenant": dict(member, tenant="outsider"),
    "ambiguous": dict(member, membership=None), "multi": dict(member, aud=[resource, issuer]),
    "future": dict(member, nbf=4102444800), "no-scope": dict(member, scope="unrelated"),
    "wrong-issuer": dict(member, iss="https://elsewhere.example"),
    "guest": dict(member, membership="guest"), "id": dict(member, token_use="id"),
    "graph": dict(member, aud="https://graph.microsoft.com"),
    "app": dict(member, principal="application"), "inactive": {"active": False},
}


class Introspection(BaseHTTPRequestHandler):
    def do_POST(self):
        params = parse_qs(self.rfile.read(int(self.headers["Content-Length"])).decode())
        if self.path == "/token":
            assert params["code"] == ["fixture"] and params["client_id"] == ["reader"]
            assert params["redirect_uri"] == [resource + "/auth/callback"]
            assert params["resource"] == [resource] and params["code_verifier"][0]
            body = json.dumps(dict(access_token="member", token_type="Bearer")).encode()
        else:
            assert self.path == "/introspect"
            assert self.headers["Authorization"] == "Basic dGVzdDpmYWtl"
            token = params["token"][0]
            if token == "offline":
                self.send_error(503)
                return
            body = json.dumps({"exp": int(time.time()) + 180, **claims.get(token, {"active": False})}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


@contextmanager
def broker(root):
    cert, key = root / "cert.pem", root / "key.pem"
    subprocess.run(["openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256",
                    "-noenc", "-days", "1", "-subj", "/CN=127.0.0.1", "-addext", "subjectAltName=IP:127.0.0.1",
                    "-addext", "basicConstraints=critical,CA:FALSE", "-keyout", key, "-out", cert],
                   cwd=root, check=True, timeout=10)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.load_cert_chain(cert, key)
    with HTTPServer(("127.0.0.1", 0), Introspection) as server:
        server.socket = context.wrap_socket(server.socket, server_side=True)
        worker = Thread(target=server.serve_forever)
        worker.start()
        try:
            yield f"https://127.0.0.1:{server.server_port}/introspect"
        finally:
            server.shutdown()
            worker.join(timeout=5)
            assert not worker.is_alive()


@contextmanager
def host(root, snapshot):
    args = [smoke["BINARY"], "serve", "--shared", "sharing.yaml", "--listen", "127.0.0.1:0"]
    if snapshot:
        args.append("--snapshot")
    with tempfile.TemporaryFile() as log, subprocess.Popen(
        args, cwd=root, stderr=log, stdin=subprocess.DEVNULL, env=dict(os.environ, AKUNA_INTROSPECTION_SECRET="fake")
    ) as process:
        def started():
            output = os.pread(log.fileno(), 8192, 0)
            assert process.poll() is None, output
            if f"Web: {resource}/web".encode() not in output:
                return False
            match = re.search(rb"Listening: (http://127\.0\.0\.1:\d+)", output)
            return match and match[1].decode()

        try:
            url = smoke["eventually"](started, details=lambda: os.pread(log.fileno(), 8192, 0))
            assert not (root / ".akuna/data/serve.json").exists()
            def ready():
                req = Request(url + "/health", headers={"Authorization": "Bearer member"})
                with smoke["HTTP"].open(req, timeout=5) as response:
                    state = json.load(response)
                    return state["ready"] and not state.get("progress")

            smoke["eventually"](ready, timeout=90)
            yield url
        finally:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                raise
        assert process.returncode == 0


def visible_results(url):
    # Compare complete ordered hits (including scores and excerpts) and
    # every non-timing statistic, with and without hidden competitors.
    methods = [("keyword", "lantern"), ("keyword", "lantrn")]
    if smoke["args"].models:
        methods += [("similarity", "lantern"), ("hybrid", "lantern")]
    results = []
    for mode, query in methods:
        hits, headers = smoke["request"](url + "/api/index/search", {"query": query, "options": {"mode": mode}}, timeout=90)
        assert len(hits) == 2 and {hit["space"] for hit in hits} == {"open"}, (mode, hits)
        stats = json.loads(headers["X-Search-Stats"])
        assert stats.pop("elapsed_ms") >= 0
        for stage in stats.values():
            if isinstance(stage, dict):
                stage.pop("elapsed_ms", None)
        results.append((hits, stats))
    return results


def check_browser(url, *, sign_out, previous=None, revoke=False):
    def request(path, status, cookie="", method="GET", context=None):
        conn = HTTPConnection(urlsplit(url).netloc, timeout=8)
        try:
            conn.request(method, path, b'{"space":"team"}' if path.endswith("refresh") else None,
                         headers={"Cookie": cookie, "Origin": resource, "Content-Type": "application/json",
                                  **({"X-Reader-Context": context} if context else {})})
            response = conn.getresponse()
            data = response.read()
            assert response.status == status, (path.split("?")[0], response.status, data[:120])
            return response.headers, data
        finally:
            conn.close()

    headers, _ = request("/auth/login", 303)
    params = parse_qs(urlsplit(headers["Location"]).query)
    assert params["code_challenge_method"] == ["S256"] and params["resource"] == [resource]
    login = headers["Set-Cookie"].split(";")[0]
    callback = "/auth/callback?" + urlencode({"state": params["state"][0], "code": "fixture"})
    request(callback, 401)
    headers, _ = request(callback, 303, login)
    request(callback, 401, login)
    assert headers["Location"] == "/web" and "HttpOnly" in headers["Set-Cookie"] and "Secure" in headers["Set-Cookie"]
    session = headers["Set-Cookie"].split(";")[0]
    assert b"team lantern updated" in request("/api/index/text?space=team&path=note.txt", 200, session)[1]
    request("/api/live/file?space=team&path=note.txt", 403, session, "DELETE")
    request("/api/index/refresh", 403, session, "POST")
    page = request("/web", 200, session)[1]
    context = re.search(rb'"readerContext":"([^"]+)"', page)[1].decode()
    request("/api/spaces", 200, session, context=context)
    if previous:
        request("/health", 409, session, context=previous)
        request("/auth/logout", 409, session, "POST", context=previous)
        request("/api/spaces", 200, session, context=context)
    if revoke:
        claims["member"] = dict(member, groups=[])
        try:
            request("/health", 401, session, context=context)
        finally:
            claims["member"] = member
        return context
    request("/mcp", 401, session, "POST")
    if not sign_out:
        return session
    request("/auth/logout", 409, session, "POST")
    request("/auth/logout", 303, session, "POST", context=context)
    stale, _ = request("/api/spaces", 401, session)
    assert stale.get("Set-Cookie") is None
    for path in ("/", "/web"):
        stale, _ = request(path, 401, session)
        assert "Max-Age=0" in stale["Set-Cookie"]
    redirect, _ = request("/", 307)
    assert redirect["Location"] == "/web"
    assert b'"signedIn":false' in request("/web", 200)[1]
    return context


def check(url, snapshot):
    def call(path, token=None, body=None, status=200, headers=None, method=None):
        if isinstance(body, dict):
            body = json.dumps(body).encode()
            mime = "application/json"
        else:
            mime = "application/octet-stream"
        auth = {"Authorization": "Bearer " + token} if token else {}
        req = Request(url + path, body, {"Content-Type": mime, **auth, **(headers or {})}, method=method)
        try:
            response = smoke["HTTP"].open(req, timeout=90 if smoke["args"].models else 12)
        except HTTPError as error:
            response = error
        with response:
            data = response.read()
            assert response.status == status, (path, token, response.status, data[:300])
            if status == 401:
                assert resource + "/.well-known/oauth-protected-resource" in response.headers["WWW-Authenticate"]
            return data, response.headers

    def mcp(name, token, args, unavailable=False):
        payload = smoke["rpc"]("tools/call", {"name": name, "arguments": args}, 2)
        raw, headers = call("/mcp", token, payload, headers={"Accept": "application/json, text/event-stream"})
        assert not headers.get("Mcp-Session-Id")
        reply = json.loads(raw)
        if unavailable:
            assert reply["error"]["code"] in (-32601, -32602) and "result" not in reply, reply
            return
        return reply["result"]

    external = {"Host": urlsplit(resource).netloc, "Origin": resource}
    call("/web", headers=external)
    call("/api/spaces", headers={**external, "Host": "library.example"}, status=403)
    call("/mcp", "member", {}, 403, {**external, "Origin": "https://library.example"})
    init = smoke["rpc"]("initialize", smoke["INIT"], 1)
    data, _ = call("/mcp", "member", init, headers={**external, "Accept": "application/json, text/event-stream"})
    assert "serverInfo" in json.loads(data)["result"]
    metadata = json.loads(call("/.well-known/oauth-protected-resource/mcp")[0])
    assert metadata["resource"] == resource and metadata["authorization_servers"] == [issuer]
    call("/.well-known/oauth-protected-resource", "unknown", status=401)
    call("/api/spaces?access_token=invalid", status=401)
    call("/api/spaces", headers={"Cookie": "__Host-reader=unrecognized"}, status=401)
    call("/api/spaces", "no-scope", status=403)
    call("/api/spaces", "offline", status=503)
    claims["revocable"] = member
    call("/api/spaces", "revocable")
    del claims["revocable"]
    call("/api/spaces", "revocable", status=401)
    call("/api/spaces", headers={"Origin": "https://untrusted.example"}, status=403)
    for token in ("ambiguous", "multi", "future", "guest", "wrong-tenant", "id", "graph", "app", "expired", "inactive", "wrong-issuer", "unknown"):
        call("/api/spaces", token, status=401)
    call("/web", headers={"Authorization": "Basic bad"}, status=401)
    call("/mcp", "member", {}, 400, {"Mcp-Session-Id": "another-user"})
    call("/mcp", "member", status=400)
    for token, expected in [(None, ["open"]), ("other", ["open", "staff"]),
                            ("member", ["open", "staff", "team", "personal"]),
                            ("wrong-group", ["open", "staff"])] + [
                                (t, ["open", "staff", "personal"]) for t in ("overage", "missing", "malformed")]:
        catalog = json.loads(call("/api/spaces", token)[0])
        assert [item["name"] for item in catalog] == expected, (token, catalog)
        assert json.loads(call("/api/index/metrics", token)[0]) == dict.fromkeys(("spaces", "files", "chunks"), len(expected))
        hits, headers = call("/api/index/search", token, {"query": "lantern", "options": {"mode": "keyword"}})
        assert sorted(item["space"] for item in json.loads(hits)) == sorted(expected)
        assert json.loads(headers["X-Search-Stats"])["prepare"]["count"] == len(expected)
        assert mcp("list_spaces", token, {})["structuredContent"]["sources"] == catalog
        if token in (None, "member"):
            result = mcp("search_index", token, {"query": "lantern", "options": {"mode": "keyword"}})
            assert sorted(hit["space"] for hit in result["structuredContent"]["hits"]) == sorted(expected)
        page = call("/web", token)[0]
        assert b"unlisted" not in page and (b"team" in page) == ("team" in expected and not snapshot)
    if smoke["args"].models and snapshot:
        for mode in ("hybrid", "similarity"):
            rows, headers = call("/api/index/search", body={"query": "lantern", "options": {"mode": mode}})
            stats = json.loads(headers["X-Search-Stats"])
            assert [hit["space"] for hit in json.loads(rows)] == ["open"]
            assert stats["mode"] == mode and stats["semantic"]["count"] == 1
    private = {"space": "team", "path": "note.txt"}
    query = "?" + urlencode(private)
    for path in ("/api/index/text", "/api/index/chunks"):
        call(path + query, "other", status=403)
    call("/api/index/files?space=team", status=403)
    call("/api/index/directory?space=team", status=403)
    assert json.loads(call("/api/index/directory?space=team", "member")[0]) == [{"path": "note.txt", "is_dir": False}]
    call("/api/index/search", "other", {"query": "lantern", "options": {"space": "team"}}, 403)
    assert mcp("read_indexed_text", "other", private)["isError"]
    expected = "team lantern updated" if snapshot else "team lantern"
    assert json.loads(call("/api/index/text" + query, "member")[0])["text"] == expected
    if snapshot:
        call("/api/live/file" + query, "member", status=404)
        return
    call("/api/live/directory?space=team", "other", status=403)
    call("/api/live/file" + query, "limited", status=403)
    call("/api/live/file?space=staff&path=note.txt", "member", status=403)
    assert call("/api/live/file" + query, "member")[0] == b"team lantern"
    assert call("/api/live/file?space=open&path=note.txt")[0] == b"open lantern"
    assert mcp("download_live_file", "other", private)["isError"]
    for token in (None, "member", "limited"):
        payload = smoke["rpc"]("tools/list", {}, 5)
        raw, _ = call("/mcp", token, payload, headers={"Accept": "application/json, text/event-stream"})
        names = {tool["name"] for tool in json.loads(raw)["result"]["tools"]}
        assert ("refresh_index" in names) == ("delete_live_file" in names) == (token == "member")
        assert ("download_live_file" in names) == (token != "limited")
        assert "get_index_status" in names and "grep_live_files" not in names
    mcp("refresh_index", "other", {"space": "team"}, unavailable=True)
    mcp("delete_live_file", None, {"space": "open", "path": "note.txt"}, unavailable=True)
    call("/api/live/file?space=open&path=note.txt", method="DELETE", status=403)
    call("/api/index/refresh", "member", {}, 403)
    call("/api/index/refresh", "other", {"space": "team"}, 403)
    call("/api/index/refresh", "member", {"space": "team"})
    for token in (None, "other", "limited"):
        call("/api/live/file" + query, token, b"blocked", 403, method="PUT")
    assert call("/api/live/file" + query, "member")[0] == b"team lantern"
    assert json.loads(call("/api/index/text" + query, "member")[0])["text"] == "team lantern"
    assert call("/api/live/file?space=open&path=note.txt")[0] == b"open lantern"
    call("/api/live/file" + query, "member", b"team lantern updated", method="PUT")
    assert call("/api/live/file" + query, "member")[0] == b"team lantern updated"

    def health(token):
        return json.loads(call("/health", token)[0])

    visible = health(None)
    assert visible["revision"] == 0 and health("member")["revision"] > 0
    private = "?space=team&path=sample.PFX"
    call("/api/live/file" + private, "member", b"syntheticplaceholder", status=201, method="POST")
    for status in (health("member"), mcp("get_index_status", "member", {})["structuredContent"]):
        assert not status["degraded"] and status["skipped"] == 1 and status["skip_reasons"] == {"name only": 1}
    for status in (health(None), mcp("get_index_status", None, {})["structuredContent"]):
        assert not status["skipped"] and not status["skip_reasons"] and status["revision"] == visible["revision"]
    call("/api/live/file" + private, "member", method="DELETE")
    assert not health("member")["skipped"]
    bad = "?space=team&path=unsupported.png"
    failure, _ = call("/api/live/file" + bad, "member", b"\x89PNG\r\n\x1a\n" + bytes(range(256)) * 2, status=422, method="POST")
    assert json.loads(failure)["applied"] and b"/tmp/" not in failure
    def availability(failed, stale):
        for token in ("member", None):
            expected = (failed, stale) if token else (0, 0)
            for status in (health(token), mcp("get_index_status", token, {})["structuredContent"]):
                assert (status["failed"], status["stale"]) == expected, status
                assert status["degraded"] == any(expected), status

    availability(1, 0)
    call("/api/live/file" + query, "member", b"\x89PNG\r\n\x1a\nbroken", status=422, method="PUT")
    availability(1, 1)
    saved = json.loads(call("/api/index/text" + query, "member")[0])
    assert saved["status"] == "stale" and saved["text"] == "team lantern updated"
    public = health(None)
    public_tool = mcp("get_index_status", None, {})["structuredContent"]
    for status in (public, public_tool):
        assert not status["degraded"] and status["last_error"] is None, status
        assert status["revision"] == visible["revision"], (visible, status)
        assert status["progress"] is None or status["progress"]["space"] == "open", status
    call("/api/live/file" + bad, "member", method="DELETE")
    availability(0, 1)
    call("/api/live/file" + query, "member", b"team lantern updated", method="PUT")
    availability(0, 0)
    assert not health("member")["degraded"] and not mcp("get_index_status", "member", {})["structuredContent"]["degraded"]


with smoke["isolated_project"]() as root, broker(root) as endpoint:
    (root / ".akuna").mkdir()
    spaces = []
    for name in ("open", "staff", "team", "personal", "unlisted"):
        (root / name).mkdir()
        (root / name / "note.txt").write_text(name + " lantern")
        spaces.append(dict(name=name, path=name, ocr=False, source_access="disabled" if name == "staff" else "read_write"))
    index = {"data_dir": ".akuna/data", "spaces": spaces}
    if smoke["args"].models:
        index["embedding_model"] = "mini_lm_l6"
    (root / ".akuna/config.akuna.json").write_text(json.dumps({"index": index}))
    policy = dict(issuer=issuer, resource=resource, introspection_endpoint=endpoint,
                  introspection_ca="cert.pem", client_id="test", tenants=["north", "south"], spaces={
                      "open": {"read": "public"}, "staff": {"read": "authenticated"},
                      "team": {"read": {"groups": {"north": ["science"]}},
                               "write": {"users": {"north": ["alex"]}}, "refresh": {"users": {"north": ["alex"]}}},
                      "personal": {"read": {"users": {"north": ["alex"]}}},
                  })
    policy_file = root / "sharing.yaml"
    policy_file.write_text(json.dumps(policy))
    assert smoke["cli"](root, "index")["updated"] == 5
    for snapshot in (False, True):
        with host(root, snapshot) as url:
            check(url, snapshot)
    (root / "open/second.txt").write_text("ocean lantern on the coast")
    assert smoke["cli"](root, "index", "--space", "open", timeout=90)["updated"] == 1
    with host(root, True) as url:
        before = visible_results(url)
    (root / "unlisted/lantrn.txt").write_text("lantern lantrn ocean lantern lighthouse")
    os.link(root / "unlisted/lantrn.txt", root / "open/alias.txt")
    (root / "open/link.txt").symlink_to(root / "unlisted/lantrn.txt")
    hidden = root / "unlisted/rival.txt"
    hidden.write_text("lantrn lantern lantern ocean lighthouse")
    assert not smoke["cli"](root, "index", timeout=90)["failures"]
    with host(root, True) as url:
        assert visible_results(url) == before
        listing = smoke["request"](url + "/api/index/files?space=open")[0]
        assert [entry["path"] for entry in listing] == ["note.txt", "second.txt"]
    policy["browser"] = dict(authorization_endpoint=issuer + "/authorize", token_endpoint=endpoint.replace("/introspect", "/token"),
                             client_id="reader")
    policy_file.write_text(json.dumps(policy))
    with host(root, False) as url:
        previous = check_browser(url, sign_out=True)
        check_browser(url, sign_out=False, previous=previous, revoke=True)
        stale = check_browser(url, sign_out=False)
    with host(root, False) as url:
        try:
            smoke["request"](url + "/web", headers={"Cookie": stale})
        except HTTPError as error:
            assert error.code == 401 and "Max-Age=0" in error.headers["Set-Cookie"]
        else:
            raise AssertionError("stale session accepted after restart")
        check_browser(url, sign_out=True)
    original_config = (root / ".akuna/config.akuna.json").read_text()
    changed = json.loads(original_config)
    changed["index"]["spaces"][0]["path"] = "replacement"
    (root / ".akuna/config.akuna.json").write_text(json.dumps(changed))
    for flag in ([], ["--snapshot"]):
        reject = subprocess.run([smoke["BINARY"], "serve", "--shared", "sharing.yaml", "--listen", "127.0.0.1:0", *flag],
                                cwd=root, capture_output=True, timeout=10,
                                env=dict(os.environ, AKUNA_INTROSPECTION_SECRET="fake"))
        assert reject.returncode and b"unverified retained sources" in reject.stderr, reject.stderr[:240]
    (root / ".akuna/config.akuna.json").write_text(original_config)
    del policy["browser"]
    del policy["spaces"]["open"]
    policy_file.write_text(json.dumps(policy))
    with host(root, True) as url:
        for path in ["/web", "/api/spaces", "/health", "/api/openapi.json", "/mcp"]:
            try:
                smoke["request"](url + path)
            except HTTPError as error:
                assert error.code == 401 and "resource_metadata=" in error.headers["WWW-Authenticate"]
            else:
                raise AssertionError(path)
    database = root / ".akuna/data/sqlite/content.sqlite3"
    assert database.is_file() and database.resolve() == database
    with sqlite3.connect(database) as connection:
        assert connection.execute("UPDATE entries SET extraction_fingerprint='legacy' WHERE space='team'").rowcount == 1
    connection.close()
    legacy = subprocess.run([smoke["BINARY"], "serve", "--snapshot", "--shared", "sharing.yaml", "--listen", "127.0.0.1:0"],
                            cwd=root, capture_output=True, timeout=10,
                            env=dict(os.environ, AKUNA_INTROSPECTION_SECRET="fake"))
    assert legacy.returncode and b"unverified retained sources" in legacy.stderr
    print("Shared authorization smoke passed")
