"""Exercise a built CLI and its loopback transports with a disposable corpus."""

import argparse
import base64
import fcntl
import io
import json
import zipfile
import os
import pty
import socket
import struct
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from pathlib import Path
from unittest.mock import patch
from urllib.error import HTTPError
from urllib.parse import urlencode
from urllib.request import ProxyHandler, Request, build_opener

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", nargs="?", type=Path, default=Path("target/debug/akuna"))
parser.add_argument("--models", action="store_true", help="exercise Burn models from a read-only cache mount")
args = parser.parse_args()
BINARY = args.binary.resolve()
HTTP = build_opener(ProxyHandler({}))
INIT = {
    "protocolVersion": "2025-06-18",
    "capabilities": {},
    "clientInfo": {"name": "smoke", "version": "1"},
}


@contextmanager
def isolated_project():
    # HOME equal to the project would select user storage instead of project storage.
    with tempfile.TemporaryDirectory() as directory:
        base = Path(directory).resolve(strict=True)
        project, home = base / "project", base / "home"
        env = {
            "HOME": home, "XDG_DATA_HOME": home / "data", "XDG_CONFIG_HOME": home / "config",
            "XDG_STATE_HOME": home / "state", "XDG_CACHE_HOME": home / ".cache",
            "XDG_RUNTIME_DIR": home / "run", "TMPDIR": home / "tmp",
        }
        if home == project or any((parent / ".akuna").exists() for parent in project.parents):
            raise RuntimeError("refusing inherited project configuration")
        for path in [project, project / ".akuna/data", home / "data/akuna/index",
                     home / "Library/Application Support/akuna/index", *env.values()]:
            if path.resolve() != path or not path.is_relative_to(base):
                raise RuntimeError("unsafe smoke test path")
        project.mkdir()
        for path in env.values():
            path.mkdir(mode=0o700)
        if args.models:
            hub = Path.home() / ".cache/huggingface/hub"
            if not hub.is_dir() or not (os.statvfs(hub).f_flag & os.ST_RDONLY):
                raise RuntimeError("--models requires a read-only Hugging Face hub mount")
            cache = home / ".cache/huggingface"
            cache.mkdir()
            (cache / "hub").symlink_to(hub, target_is_directory=True)
        with patch.dict(os.environ, {key: str(path) for key, path in env.items()}):
            yield project


def cli(root, *args, timeout=30, stderr=None):
    output = subprocess.check_output(
        [BINARY, *args], cwd=root, stdin=subprocess.DEVNULL, timeout=timeout, stderr=stderr
    )
    return json.loads(output)


def eventually(probe, *, timeout=20, details=None):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        result = probe()
        if result:
            return result
        time.sleep(0.1)
    raise TimeoutError(details() if details else "service failed to converge")


def request(url, body=None, headers=None, timeout=10):
    data = None if body is None else json.dumps(body).encode()
    req = Request(url, data, {"Content-Type": "application/json", **(headers or {})})
    with HTTP.open(req, timeout=timeout) as response:
        raw = response.read()
        if response.headers.get_content_type() == "text/event-stream":
            raw = next(line[5:] for line in raw.splitlines() if line.startswith(b"data:") and line[5:].strip())
        if response.headers.get_content_type() == "text/html":
            return raw, response.headers
        return json.loads(raw) if raw else None, response.headers


def traced_search(url, query, mode=None, *, effective):
    options = {"mode": mode} if mode else {}
    hits, headers = request(url + "/api/index/search", {"query": query, "options": options}, timeout=180)
    stats = json.loads(headers["X-Search-Stats"])
    assert stats["mode"] == effective and stats["files"]["count"] == len(hits), stats
    assert stats["prepare"]["count"] > 0, stats
    for stage, active in (("lexical", effective != "similarity"),
                          ("semantic", effective != "keyword"), ("rerank", effective == "hybrid")):
        step = stats[stage]
        if active:
            assert 0 <= step["elapsed_ms"] <= stats["elapsed_ms"] and step["count"] > 0, stats
        else:
            assert step["reason"] and "elapsed_ms" not in step, stats
    return hits


def check_reader(url, snapshot, originals=(), embeddings=False):
    page, headers = request(url + "/web")
    assert "script-src 'self'" in headers["Content-Security-Policy"]
    assert "img-src 'self'" in headers["Content-Security-Policy"]
    assert "unsafe-inline" not in headers["Content-Security-Policy"]
    assert b'rel="icon" type="image/svg+xml" href="/web/app.svg"' in page
    raw = page.split(b'id="settings">', 1)[1].split(b"</script>", 1)[0]
    assert b"<" not in raw
    settings = json.loads(raw)
    assert settings["snapshot"] == snapshot and settings["embeddings"] == embeddings
    assert settings["originals"] == list(originals)
    assert settings["instance"] and set(settings) == {"name", "snapshot", "embeddings", "originals", "instance"}
    for path, mime in (("/web/app.js", "text/javascript"), ("/web/app.css", "text/css"),
                       ("/web/app.svg", "image/svg+xml")):
        assert path.encode() in page
        with HTTP.open(url + path, timeout=10) as response:
            assert response.headers.get_content_type() == mime
            assert response.headers["Cache-Control"] == "no-store"
            asset = response.read()
            assert asset
            if path.endswith(".svg"):
                assert asset == (Path(__file__).resolve().parents[2] / "assets/icon-gradient.svg").read_bytes()
            if path.endswith(".js"):
                assert b"/web/app.svg" in asset
                for route in (b"/api/spaces", b"/api/index/files", b"/api/index/directory", b"/api/index/text",
                              b"/api/index/search", b"/api/live/directory", b"/api/live/file"):
                    assert route in asset


def release_after_contention(lease, *logs):
    def waiting():
        return all(b"index publication lease busy" in os.pread(log.fileno(), 8192, 0)
                   for log in logs)

    try:
        eventually(waiting, timeout=5, details=lambda: [os.pread(log.fileno(), 8192, 0) for log in logs])
    finally:
        fcntl.flock(lease, fcntl.LOCK_UN)


@contextmanager
def serve(root, snapshot, *, lease=None, configured=False):
    descriptor = root / ".akuna/data/serve.json"
    args = [BINARY, "serve"]
    if not configured:
        args.extend(["--listen", "127.0.0.1:0"])
    if snapshot:
        args.append("--snapshot")
    with tempfile.TemporaryFile() as log, subprocess.Popen(
        args, cwd=root, stdin=subprocess.DEVNULL, stderr=log if lease else None
    ) as process:
        try:
            if lease:
                release_after_contention(lease, log)
            def published():
                if process.poll() is not None:
                    raise RuntimeError(f"service exited {process.returncode}: {os.pread(log.fileno(), 8192, 0)}")
                return descriptor.exists()

            eventually(published)
            contents = descriptor.read_text()
            endpoint = json.loads(contents)
            assert contents == json.dumps(endpoint, indent=2, ensure_ascii=False) + "\n"
            assert endpoint["version"] == 3
            url = endpoint["url"]
            def settled():
                status = request(url + "/health")[0]
                return status["ready"] and not status["progress"]

            eventually(settled)
            assert not request(url + "/health")[0]["degraded"]
            yield url
        finally:
            process.terminate()
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                process.kill()
                raise
    assert process.returncode == 0 and not descriptor.exists()


def rpc(method, params, identifier=None):
    message = {"jsonrpc": "2.0", "method": method, "params": params}
    if identifier is not None:
        message["id"] = identifier
    return message


def initialize(url):
    headers = {"Accept": "application/json, text/event-stream"}
    result, response = request(url, rpc("initialize", INIT, 1), headers)
    headers["Mcp-Session-Id"] = response["Mcp-Session-Id"]
    headers["MCP-Protocol-Version"] = result["result"]["protocolVersion"]
    request(url, rpc("notifications/initialized", {}), headers)
    return headers


SNAPSHOT_TOOLS = {
    "list_spaces", "get_index_status", "get_index_metrics", "list_indexed_files", "list_indexed_directory",
    "read_indexed_text", "list_indexed_chunks", "search_index",
}
LIVE_TOOLS = {
    "refresh_index", "grep_live_files", "list_live_directory", "read_live_text",
    "download_live_file", "create_live_file", "replace_live_file", "delete_live_file",
}


def check_mcp(url, snapshot, hits):
    headers = initialize(url)
    tools, _ = request(url, rpc("tools/list", {}, 2), headers)
    advertised = {tool["name"]: tool for tool in tools["result"]["tools"]}
    assert advertised.keys() == (SNAPSHOT_TOOLS if snapshot else SNAPSHOT_TOOLS | LIVE_TOOLS)
    if not snapshot:
        for name in ("replace_live_file", "delete_live_file"):
            assert advertised[name]["annotations"]["destructiveHint"] is True
    params = {"name": "search_index", "arguments": {"query": "cobalt"}}
    result, _ = request(url, rpc("tools/call", params, 3), headers)
    # MCP serializes through a JSON value and may print more digits for f32.
    actual = result["result"]["structuredContent"]["hits"]
    for item, expected in zip(actual, hits, strict=True):
        assert struct.pack("f", item["score"]) == struct.pack("f", expected["score"])
        assert {**item, "score": expected["score"]} == expected


def check_stdio(root):
    messages = [
        rpc("initialize", INIT, 1),
        rpc("notifications/initialized", {}),
        rpc("tools/list", {}, 2),
    ]
    output = subprocess.check_output(
        [BINARY, "mcp", "--snapshot"], cwd=root, timeout=15,
        input="".join(json.dumps(item) + "\n" for item in messages), text=True,
    )
    replies = {m["id"]: m["result"] for m in map(json.loads, output.splitlines())}
    assert "serverInfo" in replies[1]
    assert {tool["name"] for tool in replies[2]["tools"]} == SNAPSHOT_TOOLS


def first_use(project, choice):
    (project / "intro.txt").write_text("cobalt lantern")
    master, slave = pty.openpty()
    try:
        os.write(master, f"{choice}\n".encode())
        output = subprocess.check_output(
            [BINARY, "index"], cwd=project, stdin=slave, stderr=slave, timeout=30
        )
    finally:
        os.close(master)
        os.close(slave)
    assert json.loads(output)["updated"] == 1
    directory = (project if choice == 1 else Path.home()) / ".akuna"
    assert (directory / "config.schema.json").is_file()
    user_data = (Path.home() / "Library/Application Support" if sys.platform == "darwin"
                 else Path(os.environ["XDG_DATA_HOME"]))
    stores = [project / ".akuna/data", user_data / "akuna/index"]
    assert [p.joinpath("sqlite/content.sqlite3").is_file() for p in stores] == [choice == 1, choice == 2]
    assert not any((p / "content.sqlite3").exists() for p in stores)
    saved = subprocess.check_output(
        [BINARY, "read", "--space", "project", "intro.txt"], cwd=project,
        stdin=subprocess.DEVNULL, timeout=10,
    )
    assert saved == b"cobalt lantern"


def check_auto(root):
    config = root / ".akuna/config.akuna.yaml"
    config.parent.mkdir()
    config.write_text("index:\n  data_dir: .akuna/data\n  spaces:\n    - {name: docs, path: docs, ocr: false}\n")
    (root / "docs").mkdir()
    (root / "docs/guide.txt").write_text("astronaut lunar")
    assert cli(root, "index", timeout=90)["updated"] == 1
    with serve(root, True) as url:
        check_reader(url, True, embeddings=args.models)
        hits, headers = request(url + "/api/index/search", {"query": "astronaut"}, timeout=90)
        stats = json.loads(headers["X-Search-Stats"])
        assert [h["path"] for h in hits] == ["guide.txt"]
        if args.models:
            assert stats["mode"] == "hybrid" and stats["embedding_model"] in ("mini_lm_l6", "mini_lm_l12")
            assert stats["semantic"]["count"] == stats["rerank"]["count"] == 1
        else:
            assert stats["mode"] == "keyword" and not stats["embedding_model"]
            assert "offline" in stats["semantic"]["reason"]


def check_home(root):
    home = Path.home()
    store = home / "data/akuna/index"
    assert store.resolve() == store and store.is_relative_to(root.parent)
    folder = root / ".akuna"
    folder.mkdir()
    config = folder / "config.akuna.yaml"
    for name in ("~other", "$HOME"):
        (root / name).mkdir()
        (root / name / "literal.txt").write_text("literal")
    (home / "welcome.txt").write_text("hearth")
    config.write_text("""index:
  embedding_model: disabled
  data_dir: ~/data/akuna/index
  spaces:
    - name: home
      path: "~"
      globs: ["welcome.txt"]
      ocr: false
    - name: named
      path: ~other
      ocr: false
    - name: env
      path: $HOME
      ocr: false
""")
    assert cli(root, "index")["updated"] == 3
    assert (store / "sqlite/content.sqlite3").is_file() and not (root / "~").exists()
    assert [hit["space"] for hit in cli(root, "search", "hearth")] == ["home"]
    assert {hit["space"] for hit in cli(root, "search", "literal")} == {"named", "env"}
    (home / "alias").symlink_to(root / "~other", target_is_directory=True)
    config.write_text('index:\n  embedding_model: disabled\n  data_dir: ~/data/akuna/index\n  spaces:\n    - name: home\n      path: ~/alias\n      source_access: read_only\n')
    denied = subprocess.run([BINARY, "index"], cwd=root, capture_output=True, timeout=10)
    assert denied.returncode and b"symlink" in denied.stderr



def check_archives(root):
    config = root / ".akuna/config.akuna.yaml"
    config.parent.mkdir()
    docs = root / "docs"
    docs.mkdir()
    pack = docs / "pack.zip"

    def configure(globs):
        config.write_text("index:\n  embedding_model: disabled\n  data_dir: .akuna/data\n  spaces:\n"
                          f"    - {{name: docs, path: docs, source_access: read_write, ocr: false, globs: {globs}}}\n")

    def denied(url, *suffixes):
        for suffix in suffixes:
            try:
                HTTP.open(url + "/api/live/file" + query + suffix, timeout=5)
                raise AssertionError(f"filtered download succeeded: {suffix!r}")
            except HTTPError as error:
                assert error.code == 403, (suffix, error.code)

    configure("['**/*.txt']")
    with zipfile.ZipFile(pack, "w") as z:
        z.writestr("folder/page.txt", "azure heron")
        z.writestr("folder/table.csv", "invisible")
    assert cli(root, "index")["updated"] == 1
    with serve(root, False) as url:
        query = "?space=docs&path=pack.zip"
        assert request(url + "/api/index/files?space=docs")[0][0]["path"] == "pack.zip/folder/page.txt"
        for route in ("live", "index"):
            assert request(url + "/api/" + route + "/directory" + query)[0] == [{"path": "pack.zip/folder", "is_dir": True}]
        with HTTP.open(url + "/api/live/file" + query + "/folder/page.txt", timeout=5) as response:
            assert response.read() == b"azure heron"
        denied(url, "", "/folder/table.csv")
        assert not request(url + "/api/index/search", {"query": "invisible"})[0]
    configure("['!pack.zip/']")
    assert cli(root, "index")["removed"] == 1
    with serve(root, False) as url:
        assert not request(url + "/api/live/directory?space=docs")[0]
        denied(url, "", "/folder/page.txt")
        assert not request(url + "/api/index/search", {"query": "heron"})[0]

    configure("[]")
    with zipfile.ZipFile(pack, "a") as z:
        z.writestr(".private/secret.txt", "concealed")
    with serve(root, False) as url:
        for route in ("live", "index"):
            assert request(url + "/api/" + route + "/directory" + query)[0] == [{"path": "pack.zip/folder", "is_dir": True}]
        for term in ("secret", "concealed"):
            assert not request(url + "/api/index/search", {"query": term})[0]
        denied(url, "", "/.private/secret.txt")
    with zipfile.ZipFile(pack, "w") as z:
        z.writestr("folder/page.txt", "azure heron")
        z.writestr("folder/table.csv", "invisible")
    (docs / "example.PfX").write_bytes(b"syntheticplaceholder")
    (docs / "quasar.dat").write_bytes(bytes(range(256)))
    (docs / "actual.zip").mkdir()
    (docs / "actual.zip/note.txt").write_text("physical")
    with zipfile.ZipFile(pack, "a", zipfile.ZIP_DEFLATED) as z:
        z.comment = b"footer bytes PK\x05\x06 inside comment"
        z.writestr("nested.zip", b"opaque")
        z.writestr("large.bin", bytes(8 * 1024 * 1024 + 1))
    summary = cli(root, "index")
    assert summary["skipped"] == 4 and not summary["failures"], summary
    assert cli(root, "index")["skipped"] == 4
    assert cli(root, "search", "example")[0]["preview"] == ""
    assert not cli(root, "search", "syntheticplaceholder")
    with serve(root, False) as url:
        assert request(url + "/api/live/directory?space=docs&path=actual.zip")[0] == [{"path": "actual.zip/note.txt", "is_dir": False}]
        for path in ("", "/nested.zip"):
            try:
                HTTP.open(url + "/api/live/file" + query + path, timeout=5)
                raise AssertionError("nested archive bypass")
            except HTTPError as error:
                assert error.code == 403
    docs.rename(root / "offline")
    with serve(root, True) as url:
        status = request(url + "/health")[0]
        assert status["ready"] and not status["degraded"] and status["skipped"] == 4
        assert request(url + "/api/index/text?space=docs&path=example.PfX")[0]["status"] == "name only"
        assert request(url + "/api/index/search", {"query": "quasar"})[0][0]["status"] == "unrecognized binary"
        assert request(url + "/api/index/search", {"query": "heron"})[0][0]["path"] == "pack.zip/folder/page.txt"
        for name in ("pack.zip", "pack.zip/nested.zip", "pack.zip/large.bin"):
            hits = request(url + "/api/index/search", {"query": name.split("/")[-1]})[0]
            assert name in {hit["path"] for hit in hits}, (name, hits)
    (root / "offline").rename(docs)

    unknown = docs / "quasar.dat"
    unknown.write_text("formerword")
    cli(root, "index")
    assert cli(root, "search", "formerword")[0]["path"] == unknown.name
    unknown.write_bytes(bytes(range(256)))
    assert cli(root, "index")["skipped"] == 4
    assert not cli(root, "search", "formerword")

    broken = docs / "damaged.xlsx"
    broken.write_bytes(b"PK\x03\x04truncated")
    pack.write_bytes(b"PK\x03\x04missing central directory")
    result = subprocess.run([BINARY, "index"], cwd=root, capture_output=True, timeout=20)
    report = json.loads(result.stdout)
    assert result.returncode and (report["failed"], report["stale"]) == (1, 5), report
    with serve(root, True) as url:
        for name, status in (("pack.zip", "stale"), ("damaged.xlsx", "failed")):
            hits = request(url + "/api/index/search", {"query": name})[0]
            assert any(h["path"] == name and h["status"] == status for h in hits), hits
        saved = request(url + "/api/index/text?space=docs&path=pack.zip/folder/page.txt")[0]
        assert saved["status"] == "stale" and saved["text"] == "azure heron"
    broken.unlink()
    for names in (["../escape"], ["/absolute"], ["a", "a/b"], ["link"], ["same/", "same/"]):
        with zipfile.ZipFile(pack, "w") as z:
            for name in names:
                if name == "link":
                    name = zipfile.ZipInfo(name)
                    name.external_attr = 0o120777 << 16
                z.writestr(name, "untrusted")
        result = subprocess.run([BINARY, "index"], cwd=root, capture_output=True, timeout=20)
        assert result.returncode and len(json.loads(result.stdout)["failures"]) == 1, names
        assert not (root / "escape").exists()
        assert cli(root, "search", "heron")[0]["status"] == "stale"
    pack.unlink()
    assert cli(root, "index")["removed"] == 5
    assert not cli(root, "search", "heron")

def check_sources(root):
    config = root / ".akuna/config.akuna.yaml"
    config.parent.mkdir()
    config.write_text("""index:
  embedding_model: disabled
  data_dir: .akuna/data
  spaces:
    - name: docs
      path: docs
      source_access: read_write
      ocr: false
      globs: ['!*.secret']
    - name: other
      path: other
      source_access: read_write
    - name: locked
      path: ~/sample/locked
      source_access: read_only
    - name: default
      path: default
""")
    docs = root / "docs"
    path = "folder/東京 #+&?.txt"
    sources = {"docs": docs, "other": root / "other", "locked": Path.home() / "sample/locked", "default": root / "default"}
    for name, source in sources.items():
        assert source.resolve() == source and source.is_relative_to(root.parent)
        (source / "folder").mkdir(parents=True)
        if name != "docs":
            (source / path).write_text(name)
    (docs / ".ignore").write_text("ignored/\n")
    (docs / "ignored").mkdir()
    (docs / "private.secret").write_text("private")
    (docs / "link").symlink_to(root / "other")
    (docs / "alias").symlink_to(root / "other" / path)
    assert cli(root, "index")["updated"] == 3
    origin = "https://reader.example:9443"
    server = root / ".akuna/server.akuna.json"
    server.write_text(json.dumps({"server": {"port": 0, "interfaces": ["127.0.0.1"], "host_address": origin}}))
    with serve(root, False, configured=True) as url:
        assert url.startswith("http://127.0.0.1:"), url
        assert cli(root, "spaces") == request(url + "/api/spaces")[0]
        page, _ = request(url + "/web", headers={"Host": "reader.example:9443", "Origin": origin})
        assert b"/web/app.js" in page
        check_reader(url, False, ("docs", "other", "locked"))
        api = url + "/api/"
        mcp = url + "/mcp"
        headers = initialize(mcp)

        def call(tool, arguments, failed=False):
            params = {"name": tool, "arguments": arguments}
            result, _ = request(mcp, rpc("tools/call", params, 4), headers, timeout=30)
            if "error" in result:
                assert failed and result["error"]["code"] == -32602, result
                return None
            reply = result["result"]
            assert reply.get("isError", False) == failed, (tool, str(reply)[:400])
            return reply["structuredContent"]

        def http(method, args, body=None, status=200, extra=None):
            req = Request(api + "live/file?" + urlencode(args), body,
                          {"Content-Type": "application/octet-stream", **(extra or {})}, method=method)
            try:
                response = HTTP.open(req, timeout=30)
            except HTTPError as error:
                response = error
            with response:
                raw = response.read()
                assert response.code == status, (method, args, response.code, raw[:400])
                if method == "GET" and status == 200:
                    assert response.headers["Content-Disposition"] == "attachment"
                    assert response.headers["X-Content-Type-Options"] == "nosniff"
                    return raw
                return json.loads(raw) if raw else None

        def listing(directory, expected):
            params = {"space": "docs"}
            if directory:
                params["path"] = directory
            assert request(api + "live/directory?" + urlencode(params))[0] == expected
            assert call("list_live_directory", params)["entries"] == expected

        def indexed(term, present, expected=path):
            query = {"query": term, "options": {"space": "docs"}}
            hits = request(url + "/api/index/search", query)[0]
            assert [hit["path"] for hit in hits] == ([expected] if present else []), hits
            assert [h["path"] for h in call("search_index", query)["hits"]] == [h["path"] for h in hits]

        item = {"space": "docs", "path": path}
        assert call("list_spaces", {})["sources"] == request(api + "spaces")[0]
        saved = {**item, "space": "other"}
        assert call("refresh_index", saved)["unchanged"] == 1
        files = request(api + "index/files?space=other")[0]
        chunks = request(api + "index/chunks?" + urlencode(saved))[0]
        metrics = request(api + "index/metrics")[0]
        for folder, expected in [("", {"path": "folder", "is_dir": True}), ("folder", {"path": path, "is_dir": False})]:
            params = {"space": "other", "path": folder}
            assert request(api + "index/directory?" + urlencode(params))[0] == [expected]
            assert call("list_indexed_directory", params)["entries"] == [expected]
        assert call("list_indexed_files", {"space": "other"})["files"] == files
        assert call("list_indexed_chunks", saved)["chunks"] == chunks
        assert call("get_index_metrics", {}) == metrics == {"spaces": 4, "files": 3, "chunks": 3}
        grep = {"space": "other", "options": {"pattern": "other"}}
        matches = call("grep_live_files", grep)
        assert matches == request(url + "/api/live/grep", grep)[0] and path in matches["output"]
        grep["space"] = "unknown"
        call("grep_live_files", grep, True)
        try:
            request(url + "/api/live/grep", grep)
            raise AssertionError("accepted unknown Space")
        except HTTPError as error:
            assert error.code == 400 and b"unknown Space" in error.read()
        listing("", [{"path": "folder", "is_dir": True}])
        listing("folder", [])
        http("POST", item, b"x", 403, {"Origin": "https://example.invalid"})
        http("POST", item, b"x", 415, {"Content-Type": "text/plain"})
        for bad in ("../other/" + path, str(root / "other" / path), "folder/../x"):
            target = {**item, "path": bad}
            http("GET", target, status=400)
            call("create_live_file", {**target, "content": "blocked"}, True)
        for bad in ("link/" + path, "alias", "private.secret", "ignored/new.txt", ".hidden"):
            target = {**item, "path": bad}
            http("PUT", target, b"blocked", 403)
            call("download_live_file", target, True)
            call("delete_live_file", target, True)
        http("DELETE", {**item, "path": "folder"}, status=403)
        call("delete_live_file", {**item, "path": "folder"}, True)
        for space in ("default", "locked"):
            target = {**item, "space": space}
            http("GET", target, status=403 if space == "default" else 200)
            http("DELETE", target, status=403)
            call("replace_live_file", {**target, "content": "blocked"}, True)
            assert (sources[space] / path).read_text() == space
        home_path = {**item, "path": "~/sample/locked/" + path}
        http("GET", home_path, status=404)
        call("read_live_text", home_path, True)
        assert call("read_live_text", {**item, "space": "locked"})["text"] == "locked"
        call("read_live_text", {**item, "space": "default"}, True)

        for use_mcp in (False, True):
            def change(method, target, content=None, partial=False):
                if use_mcp:
                    args = dict(target)
                    if isinstance(content, bytes):
                        args.update(content=base64.b64encode(content).decode(), encoding="base64")
                    elif content is not None:
                        args.update(content=content)
                    tool = {
                        "POST": "create_live_file", "PUT": "replace_live_file", "DELETE": "delete_live_file",
                    }[method]
                    result = call(tool, args, partial)
                else:
                    status = 422 if partial else (201 if method == "POST" else 200)
                    body = content.encode() if isinstance(content, str) else content
                    result = http(method, target, body, status)
                assert result["applied"] and bool(result["refresh"]["failures"]) == partial, result

            http("PUT", item, b"missing", 404)
            call("replace_live_file", {**item, "content": "missing"}, True)
            change("POST", item, "sapphire café")
            http("POST", item, b"clobber", 409)
            call("create_live_file", {**item, "content": "clobber"}, True)
            assert http("GET", item) == (docs / path).read_bytes() == "sapphire café".encode()
            assert call("read_live_text", item)["text"] == "sapphire café"
            listing("folder", [{"path": path, "is_dir": False}])
            indexed("sapphire", True)
            assert request(api + "index/files?space=docs")[0][0]["path"] == path
            change("PUT", item, "vermillion")
            indexed("sapphire", False)
            indexed("vermillion", True)
            assert call("read_indexed_text", item)["text"] == "vermillion"
            change("DELETE", item)
            indexed("vermillion", False)
            assert not request(api + "index/files?space=docs")[0] and not (docs / path).exists()
            http("GET", item, status=404)
            call("delete_live_file", item, True)
            sibling = {**item, "space": "other"}
            assert http("GET", sibling) == b"other" and call("read_live_text", sibling)["text"] == "other"

            # Invalid PNG forces an extraction failure after publication.
            binary = {**item, "path": "bad.png"}
            blob = b"\x89PNG\r\n\x1a\n" + bytes(range(256)) * 4097
            change("POST", binary, blob, partial=True)
            assert request(url + "/health")[0]["degraded"]
            assert http("GET", binary) == blob
            first = call("download_live_file", binary)
            second = call("download_live_file", {**binary, "offset": first["next_offset"]})
            assert second["next_offset"] is None
            assert b"".join(base64.b64decode(part["content_base64"]) for part in (first, second)) == blob
            change("PUT", binary, blob[:512], partial=True)
            assert base64.b64decode(call("download_live_file", binary)["content_base64"]) == blob[:512]
            assert "download_live_file" in call("read_live_text", binary, True)["error"]
            change("DELETE", binary)
            assert not request(url + "/health")[0]["degraded"]
        assert (root / "other" / path).read_text() == "other"

        def archive(entries):
            out = io.BytesIO()
            with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
                for key, value in entries.items():
                    z.writestr(key, value)
            return out.getvalue()

        pack = {"space": "docs", "path": "bundle.zip"}
        member = dict(pack, path="bundle.zip/" + path)
        sample = "marine goldfinch".encode()
        packed = archive({path: sample, "hidden.secret": "forbiddenword"})
        http("POST", pack, packed, 201)
        indexed("goldfinch", True, member["path"])
        indexed("forbiddenword", False)
        listing("bundle.zip/folder", [{"path": member["path"], "is_dir": False}])
        assert call("read_indexed_text", member)["text"] == sample.decode()
        assert call("read_live_text", member)["text"] == sample.decode()
        assert http("GET", member) == sample
        assert base64.b64decode(call("download_live_file", member)["content_base64"]) == sample
        for denied in (pack, dict(pack, path="bundle.zip/hidden.secret")):
            http("GET", denied, status=403)
            call("download_live_file", denied, True)
        http("PUT", member, b"blocked", 403)
        call("delete_live_file", member, True)
        assert http("GET", member) == sample
        grep = {"space": "docs", "options": {"pattern": "goldfinch|forbiddenword"}}
        matches = call("grep_live_files", grep)
        assert matches == request(api + "live/grep", grep)[0]
        assert member["path"] in matches["output"] and "forbiddenword" not in matches["output"]
        damaged = http("PUT", pack, packed[:32], 422)
        assert damaged["refresh"]["stale"] == 2
        assert call("read_indexed_text", member)["status"] == "stale"
        indexed("goldfinch", True, member["path"])
        assert call("get_index_status", {})["degraded"]
        (docs / "bundle.zip").write_bytes(packed)
        assert call("refresh_index", member)["failures"] == []
        assert not call("get_index_status", {})["degraded"]

        revised = archive({"next.txt": "sundial", "sample.P12": b"syntheticplaceholder"})
        http("PUT", pack, revised)
        assert http("GET", pack) == revised
        indexed("goldfinch", False)
        indexed("sundial", True, "bundle.zip/next.txt")
        indexed("syntheticplaceholder", False)
        assert call("get_index_status", {})["skipped"] == 1
        # Preserve one stale member, update its good sibling and flag a bad new document.
        out = io.BytesIO()
        with zipfile.ZipFile(out, "w") as z:
            z.writestr("next.txt", b"wrongcrc")
            z.writestr("other.txt", "freshsibling")
            z.writestr("damaged.docx", b"PK\x03\x04truncated")
            z.writestr("large.xlsx", bytes(8 * 1024 * 1024 + 1), compress_type=zipfile.ZIP_DEFLATED)
        broken = out.getvalue().replace(b"wrongcrc", b"badbytes")
        for _ in range(2):
            report = http("PUT", pack, broken, 422)["refresh"]
            health = call("get_index_status", {})
            for status in (report, health):
                assert (status["stale"], status["failed"], status["skipped"]) == (1, 1, 1), status
            assert len(report["failures"]) == 2
            indexed("freshsibling", True, "bundle.zip/other.txt")
            indexed("sundial", True, "bundle.zip/next.txt")
        http("DELETE", pack)
        indexed("sundial", False)
        assert not request(url + "/health")[0]["skipped"]
    with socket.create_server(("127.0.0.1", 0)) as occupied:
        port = occupied.getsockname()[1]
        server.write_text(json.dumps({"server": {"port": port, "interfaces": ["::1"]}}))
        with serve(root, True) as url:
            assert url.startswith("http://127.0.0.1:"), url
            check_reader(url, True)
            api = url + "/api/"
            http("POST", item, b"blocked", 404)
            assert not (docs / path).exists()


def search_burst(root, hits, stderr=None):
    def search(delay):
        time.sleep(delay / 1000)
        assert cli(root, "search", "cobalt", timeout=10, stderr=stderr) == hits

    with ThreadPoolExecutor(6) as pool:
        list(pool.map(search, [0, 0, 3, 15, 30, 150]))


def check_contention(root, hits):
    data = root / ".akuna/data"
    with (data / "publication.lock").open("rb") as lease, patch.dict(
        os.environ, RUST_LOG="warn,akuna_core::indexing::storage=trace"
    ):
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        start = time.monotonic()
        busy = subprocess.run([BINARY, "search", "cobalt"], cwd=root,
                              capture_output=True, timeout=10)
        assert busy.returncode and b"index is in use" in busy.stderr and not busy.stdout
        assert time.monotonic() - start >= 1 and busy.stderr.count(b"index publication lease busy") >= 2
        with (tempfile.TemporaryFile() as reads, tempfile.TemporaryFile() as writes,
              ThreadPoolExecutor(2) as pool):
            readers = pool.submit(search_burst, root, hits, reads)
            refresh = pool.submit(cli, root, "index", stderr=writes)
            release_after_contention(lease, reads, writes)
            readers.result()
            assert refresh.result()["unchanged"] == 1
        fcntl.flock(lease, fcntl.LOCK_EX | fcntl.LOCK_NB)
        with serve(root, True, lease=lease):
            for name in ("content.sqlite3", "content.sqlite3-wal", "content.sqlite3-shm"):
                assert (data / "sqlite" / name).is_file() and not (data / name).exists(), name
            descriptor = (data / "serve.json").read_bytes()
            rival = subprocess.run([BINARY, "serve", "--listen", "127.0.0.1:0"],
                                   cwd=root, capture_output=True, timeout=10)
            assert rival.returncode and b"already has an owner" in rival.stderr
            assert (data / "serve.json").read_bytes() == descriptor
            assert cli(root, "search", "cobalt") == hits
    (data / "lexical").rename(root / "before-repair")
    search_burst(root, hits)
    assert cli(root, "index")["unchanged"] == 1


def check_watcher(root):
    """Only external filesystem changes drive this live index."""
    notes, archive = root / "work/notes", root / "saved/archive"
    notes.mkdir(parents=True)
    archive.mkdir(parents=True)
    (root / ".akuna").mkdir()
    (root / ".akuna/config.akuna.yaml").write_text("""index:
  embedding_model: disabled
  data_dir: .akuna/data
  spaces:
    - name: notes
      path: work/notes
      globs: ['!*.secret']
      ocr: false
    - name: archive
      path: saved/archive
      follow: true
      ocr: false
""")
    (archive / "anchor.txt").write_text("cedar anchor")
    (notes / "private.secret").write_text("cedar excluded")
    (root / "outside").mkdir()
    (root / "outside/leak.txt").write_text("cedar forbidden")
    (archive / "escape").symlink_to(root / "outside", target_is_directory=True)
    expected = {("archive", "anchor.txt"): "cedar anchor"}
    previous = set()

    def verify(step, degraded=False):
        last = {}

        def converged():
            health = request(url + "/health")[0]
            catalog = request(url + "/api/spaces")[0]
            counts = {item["name"]: item["files"] for item in catalog}
            results = request(url + "/api/index/search", {"query": "cedar"})[0]
            hits = {(h["space"], h["path"]): h["preview"] for h in results}
            last.update(health=health, counts=counts, hits=hits)
            return (health["ready"] and health["degraded"] == degraded and hits == expected
                    and counts == {s: sum(k[0] == s for k in expected) for s in ("notes", "archive")})

        eventually(converged, details=lambda: f"{step}: expected {expected}, observed {last}")
        for space, path in previous | expected.keys():
            query = urlencode({"space": space, "path": path})
            try:
                saved = request(url + "/api/index/text?" + query)[0]["text"]
            except HTTPError as error:
                if error.code != 404:
                    raise
                saved = None
            assert saved == expected.get((space, path)), (step, space, path, saved)
        previous.clear()
        previous.update(expected)

    with serve(root, False) as url:
        verify("initial filters")
        folder = notes / "nested"
        folder.mkdir()
        doc = folder / "draft.txt"
        doc.write_text("cedar first")
        key = ("notes", "nested/draft.txt")
        expected[key] = "cedar first"
        verify("nested create")
        for revision in range(12):
            expected[key] = f"cedar revision {revision}"
            staging = folder / ".saving"
            staging.write_text(expected[key])
            staging.replace(doc)
        verify("atomic saves")
        rules = root / ".ignore"
        rules.write_text("work/notes/nested/\n")
        text = expected.pop(key)
        verify("new ancestor ignore")
        rules.unlink()
        expected[key] = text
        verify("ignore removed")
        folder.rename(archive / "nested")
        (archive / "alias").symlink_to("nested", target_is_directory=True)
        real, alias = ("archive", key[1]), ("archive", "alias/draft.txt")
        expected[real] = expected[alias] = expected.pop(key)
        verify("cross-Space move")
        moved = archive / key[1]
        moved.write_text("cedar revised")
        expected[real] = expected[alias] = "cedar revised"
        verify("alias edit")
        moved.unlink()
        del expected[real], expected[alias]
        verify("alias removal")
        archive.rename(root / "offline")
        verify("retain unavailable Space", degraded=True)
        (root / "offline").rename(archive)
        verify("root restored")
        (archive / "anchor.txt").write_text("cedar restored")
        expected["archive", "anchor.txt"] = "cedar restored"
        verify("edit after rearm")
    (archive / "anchor.txt").write_text("cedar offline")
    expected["archive", "anchor.txt"] = "cedar offline"
    with serve(root, False) as url:
        verify("restart reconciliation")


def check(root):
    config = root / ".akuna/config.akuna.yaml"
    config.parent.mkdir()
    config.write_text("index:\n  embedding_model: disabled\n  data_dir: .akuna/data\n  spaces:\n    - name: docs\n      path: notes\n      ocr: false\n")
    notes = root / "notes"
    notes.mkdir()
    document = notes / "one #+&?.txt"
    body = "東京 café " * 100 + "cobalt lantern"
    document.write_text(body)
    read = [BINARY, "read", "--space", "docs", document.name]
    for command in ([BINARY, "search", "cobalt"], read):
        missing = subprocess.run(command, cwd=root, capture_output=True, timeout=10)
        assert missing.returncode and b"index` first" in missing.stderr
        assert not (config.parent / "data").exists()
    assert cli(root, "index")["updated"] == 1
    assert cli(root, "index")["unchanged"] == 1
    spaces = cli(root, "spaces")
    assert spaces == [{"name": "docs", "files": 1, "chunks": 1}]
    files = cli(root, "files", "--space", "docs")
    assert files == [{"space": "docs", "path": document.name, "bytes": len(body.encode()), "chunks": 1}]
    hits = cli(root, "search", "cobalt")
    assert len(hits) == 1 and hits[0]["path"] == document.name
    assert "cobalt lantern" in hits[0]["preview"] and hits[0]["preview"] in body
    assert len(hits[0]["preview"]) <= 400
    check_contention(root, hits)
    for snapshot in (False, True):
        if snapshot:
            notes.rename(root / "offline")
            (config.parent / "data/lexical").rename(root / "old-lexical")
        with serve(root, snapshot) as url:
            search_burst(root, hits)
            check_reader(url, snapshot)
            assert request(url + "/api/index/directory?space=docs")[0] == [{"path": document.name, "is_dir": False}]
            paths = request(url + "/api/openapi.json")[0]["paths"]
            expected = {
                "/health": {"get"}, "/api/spaces": {"get"}, "/api/index/metrics": {"get"},
                "/api/index/directory": {"get"}, "/api/index/files": {"get"}, "/api/index/text": {"get"},
                "/api/index/chunks": {"get"}, "/api/index/search": {"post"},
            }
            if not snapshot:
                expected.update({
                    "/api/index/refresh": {"post"}, "/api/live/grep": {"post"},
                    "/api/live/directory": {"get"}, "/api/live/file": {"get", "post", "put", "delete"},
                })
            assert {path: set(methods) for path, methods in paths.items()} == expected
            try:
                request(url + "/health", headers={"Origin": "https://example.invalid"})
                raise AssertionError("accepted foreign origin")
            except HTTPError as error:
                assert error.code == 403
            assert traced_search(url, "cobalt", effective="keyword") == hits
            if snapshot:
                for path in ("missing/**", "*.txt"):
                    empty, headers = request(url + "/api/index/search", {
                        "query": "zucchini", "options": {"path": path, "mode": "keyword"},
                    })
                    stats = json.loads(headers["X-Search-Stats"])
                    assert not empty and stats["prepare"]["count"] == int(path == "*.txt"), stats
                    for stage in ("lexical", "files"):
                        step = stats[stage]
                        if path == "*.txt":
                            assert step["count"] == 0 and step["elapsed_ms"] >= 0, stats
                        else:
                            assert step == {"reason": "No eligible chunks"}, stats
            assert cli(root, "search", "cobalt") == hits
            assert subprocess.check_output(read, cwd=root, timeout=10) == body.encode()
            check_mcp(url + "/mcp", snapshot, hits)
            query = "?" + urlencode({"space": "docs", "path": document.name})
            api = url + "/api/"
            assert cli(root, "spaces") == request(api + "spaces")[0] == spaces
            assert cli(root, "files", "--space", "docs") == request(api + "index/files?space=docs")[0] == files
            assert cli(root, "files", "--space", "docs", "--offset", "1") == []
            assert request(api + "index/text" + query)[0]["text"] == body
            assert request(api + "index/chunks" + query)[0][0]["text"] == body
            if not snapshot:
                assert cli(root, "index")["unchanged"] == 1
                grep = request(url + "/api/live/grep", {"options": {"pattern": "cobalt"}})
                assert "cobalt" in grep[0]["output"]
                invalid = notes / "bad.png"
                invalid.write_bytes(b"\x89PNG\r\n\x1a\n" + bytes(300))
                eventually(lambda: request(url + "/health")[0]["degraded"])
                assert cli(root, "index", "--space", "docs", document.name)["unchanged"] == 1
                assert request(url + "/health")[0]["degraded"]
                invalid.unlink()
                eventually(lambda: not request(url + "/health")[0]["degraded"])
                document.write_text("amethyst")

                def changed():
                    matches = request(api + "index/search", {"query": "amethyst"})[0]
                    return ([(h["space"], h["path"], h["preview"]) for h in matches]
                            == [("docs", document.name, "amethyst")])

                eventually(changed, details=lambda: ("edit", request(url + "/health")[0]))
                assert request(api + "index/text" + query)[0]["text"] == "amethyst"
                assert not request(api + "index/search", {"query": "cobalt"})[0]
                document.unlink()
                eventually(lambda: request(api + "index/metrics")[0]["files"] == 0)
                assert not request(api + "index/search", {"query": "amethyst"})[0]
                document.write_text(body)
                eventually(lambda: request(api + "index/search", {"query": "cobalt"})[0] == hits)
                original = config.read_text()
                config.write_text(original.replace("docs", "other"))
                failed = subprocess.run([BINARY, "search", "cobalt"], cwd=root,
                                        capture_output=True, timeout=10)
                assert failed.returncode and b"restart" in failed.stderr
                config.write_text(original)
    check_stdio(root)
    assert subprocess.check_output(read, cwd=root, timeout=10) == body.encode()
    missing = subprocess.run([*read[:-1], "../" + document.name], cwd=root, capture_output=True, timeout=10)
    assert missing.returncode and not missing.stdout
    assert cli(root, "search", "cobalt") == hits
    (root / "offline").rename(notes)
    document.write_bytes(b"\x89PNG\r\n\x1a\n" + bytes(300))
    (notes / "two.txt").write_text("lunar astronaut")
    result = subprocess.run([BINARY, "index"], cwd=root, capture_output=True, timeout=30)
    assert result.returncode != 0
    summary = json.loads(result.stdout)
    assert summary["updated"] == 1 and len(summary["failures"]) == 1
    assert cli(root, "search", "cobalt")[0]["preview"] == hits[0]["preview"]
    assert cli(root, "search", "astronaut")[0]["path"] == "two.txt"
    assert summary["stale"] == 1
    assert cli(root, "files", "--space", "docs", "--limit", "1") == [dict(files[0], status="stale")]
    assert cli(root, "files", "--space", "docs", "--offset", "1")[0]["path"] == "two.txt"
    if args.models:
        notes.rename(root / "offline")
        original = config.read_text()
        config.write_text(original.replace("embedding_model: disabled", "embedding_model: mini_lm_l6"))
        for mode in ("similarity", "hybrid"):
            ranked = cli(root, "search", "astronaut", "--mode", mode, timeout=600)
            assert ranked[0]["path"] == "two.txt"
        with serve(root, True) as url:
            check_reader(url, True, embeddings=True)
            for mode in (None, "similarity", "keyword"):
                ranked = traced_search(url, "astronaut", mode, effective=mode or "hybrid")
                assert ranked[0]["path"] == "two.txt"
            try:
                request(url + "/api/index/search", {"query": "moon " * 550}, timeout=180)
                raise AssertionError("accepted oversized reranker query")
            except HTTPError as error:
                assert error.code == 400 and b"shorten" in error.read()
            assert not request(url + "/health")[0]["degraded"]
        config.write_text(original)
        result = subprocess.run([BINARY, "index"], cwd=root, capture_output=True, timeout=30)
        assert result.returncode != 0 and json.loads(result.stdout)["removed"] == 0
        assert cli(root, "search", "cobalt")[0]["preview"] == hits[0]["preview"]


if __name__ == "__main__":
    for choice in (1, 2):
        with isolated_project() as project:
            first_use(project, choice)
    with isolated_project() as project:
        check(project)
    with isolated_project() as project:
        check_auto(project)
    with isolated_project() as project:
        check_home(project)
    with isolated_project() as project:
        check_sources(project)
    with isolated_project() as project:
        check_archives(project)
    with isolated_project() as project:
        check_watcher(project)
    print("Local smoke passed")
