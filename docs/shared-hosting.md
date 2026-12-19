# Shared hosting

Use `akuna serve --shared /etc/library/sharing.yaml` only on a trusted host.
Terminate HTTPS at a trusted gateway on a dedicated origin. Forward the
original path, query, Origin, Authorization and cookies. Preserve the exact
resource Host including its external port, or rewrite Host to the bound
loopback endpoint. Disable caching and credential or callback query logging.
The policy's `resource` is the advertised origin. A configured
`server.host_address` must match it. Forwarded headers grant no trust.

[Listener defaults](../README.md#listeners-and-local-clients) include both
wildcard families inside a detected container. Keep its network private.
For a gateway on the container host, publish only to host loopback, e.g.
`-p 127.0.0.1:9876:9876`. Restrict backend access to the trusted gateway.
The service itself speaks plain HTTP. A bridge peer receives only shared
policy grants. Ordinary local mode rejects non-loopback peers even when
a port mapping preserves a localhost Host header.
Never expose an ordinary local server, CLI or stdio MCP through the gateway.
Local OS users with filesystem access remain trusted. A shared process
holds the same exclusive index lease and publishes no CLI discovery file.

## One policy file

Set `AKUNA_INTROSPECTION_SECRET` in the server environment. Keep this file,
secrets and service configuration outside all indexed roots. Replace the
synthetic identifiers and URLs with values from your broker. Restart after
configuration changes. For an already configured index with these Spaces,
the complete minimum policy for mixed reading is

```yaml
issuer: https://identity.example
resource: https://library.example
introspection_endpoint: https://identity.example/introspect
client_id: library-resource
tenants: [north]
spaces:
  handbook:
    read: authenticated
  announcements:
    read: public
```

Missing grants deny. `authenticated` covers verified members of the global
trusted tenants. `public` also allows anonymous reading. Supplied credentials
must still validate. A bearer token always needs the corresponding scope.
Both broad settings include originals **only** when the Space enables
`source_access`. Neither grants edits or refresh. Additional entries under
`spaces` can select stable broker subjects or tenant-specific group IDs.

```yaml
  research:
    read:
      users: {north: [subject-17]}
      groups: {north: [group-42]}
    write: {users: {north: [subject-17]}}
    refresh: {groups: {north: [group-53]}}
```

| Operation | Bearer scope | Further requirements |
| --- | --- | --- |
| Catalog, metrics, files, text, chunks, search and trace | `index:read` | read grant |
| Directory, original, preview | `live:read` | read grant and live read access |
| Create, replace, delete | `live:write` | explicit write grant and `read_write` |
| Refresh | `index:refresh` | explicit refresh grant and a named Space |

Selections match users **or** groups. No implied grants between operations.
Snapshots omit all live operations and refresh. Live grep stays local.
Shared hosting, including snapshots, requires Linux or an Apple target.
Use disjoint roots with link following disabled. Keep source trees on
trusted mounts. Do not alias them through bind mounts. File opens walk
from the root using no-follow directory handles and reject hard links.
Other platforms may index locally but cannot attest to these guarantees.

Before serving retained content, the host checks the source root, traversal
settings and file-opening policy. Older fingerprints (including
`single-link-v1`), local-only imports and repointed entries fail closed.
With hosting stopped, run `akuna index` locally using the current full build
on a supported platform with the intended roots available. Resolve failures
and review retained data before sharing. Unavailable sources can leave
older entries intact. A verified snapshot can then run without live sources.

`GET /health` and MCP `get_index_status` report progress, failures and
revision for readable Spaces. Private updates do not advance a public
reader's revision. Detailed failure paths stay in the host log.
Shared lexical search
builds a temporary in-memory index of eligible chunks per query to isolate
term statistics. Budget for that cost and rate-limit the gateway.

## Broker contract

Use an OAuth authorization server with [resource indicators](https://www.rfc-editor.org/rfc/rfc8707.html),
authorization code with mandatory PKCE S256, exact registered redirects,
client-specific consent and [dynamic registration](https://www.rfc-editor.org/rfc/rfc7591.html).
Use its own policies to restrict clients, redirection and consent. Akuna
never accepts upstream ID tokens or registers clients on behalf of callers.

Configure authenticated HTTPS [introspection](https://www.rfc-editor.org/rfc/rfc7662.html)
with client secret basic. The broker validates the token and vouches for
all claims. Supply `introspection_ca: /path/to/ca.pem` for a private CA
if needed. This trust also applies to the browser token endpoint. Do not
forward user-controlled identity headers or token fields as broker claims.
A successful response for the example above would include

```json
{
  "active": true, "iss": "https://identity.example",
  "aud": "https://library.example", "token_type": "Bearer",
  "token_use": "access", "exp": 1900000000, "client_id": "reader",
  "sub": "subject-17", "tenant": "north", "membership": "member",
  "principal": "delegated_user", "scope": "index:read live:read",
  "groups_complete": true, "groups": ["group-42"]
}
```

Require an unexpired delegated user token, exact issuer and sole audience,
trusted tenant and confirmed member. Respect `nbf` when present. Reject
application-only, Graph, guest and ambiguous identities. User IDs are stable
subjects unique across the pinned issuer, additionally qualified by tenant.
Never use email or display names.
Missing, incomplete, malformed or overage group claims grant no group rights.
Set `groups_complete` only for an authoritative list. Preserve overage markers
or omit completeness. Independent user grants still work. No directory lookups.

### Microsoft 365 through Entra ID

For a single example tenant, configure the broker's OIDC upstream with
issuer `https://login.microsoftonline.com/11111111-1111-4111-8111-111111111111/v2.0`.
Use the broker's exact callback in that tenant's application registration.
Validate signature, issuer, audience, nonce and tenant. Map this verified
`tid` to `north` and the immutable `(tid, oid)` pair to a stable broker
subject. Require verified employee/member provenance and delegated user
login before setting `membership` and `principal`. Tenant ID alone cannot
exclude guests. Configure immutable group object IDs and handle
[Entra group overage](https://learn.microsoft.com/en-us/entra/identity-platform/access-token-claims-reference).
Do not grant membership when the upstream cannot prove it. Other OIDC
upstreams can map their verified issuer and subject the same way. The
broker must normalize claims and issue its own resource-bound token.

### Clients

- HTTP and [MCP](https://modelcontextprotocol.io/specification/2025-11-25/basic/authorization)
  clients discover the issuer through the 401 challenge or
  `/.well-known/oauth-protected-resource` (also available with `/mcp` appended).
  Public reads may succeed immediately. Discover the broker's metadata,
  register there if needed, request `resource=https://library.example`
  at authorization and exchange, then send `Authorization: Bearer …`
  on every request. Shared MCP uses stateless HTTP POST with JSON replies.
  No session headers, cookie authentication, GET event channels or resumption.
- To enable **Sign in** in the web reader, register a public browser client
  for exactly `https://library.example/auth/callback` and add the following
  top-level block. Use the broker's actual endpoints.

```yaml
browser:
  client_id: library-reader
  authorization_endpoint: https://identity.example/authorize
  token_endpoint: https://identity.example/token
```

The app exchanges the code with the Rust [oauth2](https://docs.rs/oauth2/latest/oauth2/)
client, checks one-use state and PKCE, and keeps tokens in memory. Cookies
are opaque, Secure, HttpOnly, host-only and SameSite=Lax. Browser sessions
are read-only even with broader token scopes. Login state lasts five minutes.
Sessions end at expiry, one hour, local sign-out or restart. No refresh
tokens, shared session store or provider-wide logout. Use one instance.
Each request rechecks the token. A separate `X-Reader-Context` marker binds
reader requests to the current session. It grants no access. A changed
session or changed read grants clear the displayed content on the next
check. Reopen the reader to sign in again. A stale cookie receives 401
and is cleared. A file-level 403 leaves the session intact.
Responses stop streaming at token expiry.
An already admitted write may finish. Check its result before retrying.
Invalid credentials return 401, insufficient grants deny access, and broker
unavailability fails closed for credentials. Anonymous public access does
not depend on an introspection round trip.
