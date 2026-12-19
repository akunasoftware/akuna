# Embedded reader

Rust owns the embedded reader, HTTP API and MCP. See [listener defaults](../README.md#listeners-and-local-clients) for container and VM access.
Use `akuna serve` and open `http://127.0.0.1:9876/web`. This needs no
JavaScript runtime on the server.

## UI development

Use Node 24 and npm from `nix develop`. Start the Rust binary with
`serve` in a disposable project. In another terminal at the repo root run

```sh
cd src-web
npm ci --ignore-scripts
npm run dev
```

Open `http://127.0.0.1:9877/` for Svelte source updates and hot reload.
Port 9876 continues to serve the embedded build. Vite reads the same
presentation hints from `/web/settings.json` and proxies only reader
requests to the loopback backend. It checks Host, Origin, route and
method before translating the origin. File writes, refresh and MCP
stay off the proxy. Shared hosting omits this settings route. Test
shared authentication through the embedded reader at its HTTPS origin.

Both ports fail on conflict. To change the pair, start Rust with
`serve --listen 127.0.0.1:19876` and run
`AKUNA_DEV_BACKEND_PORT=19876 npm run dev -- --port 19877` in `src-web`.
For a dynamic Rust port, use the printed port as `AKUNA_DEV_BACKEND_PORT`.
Only Rust owns the store and local CLI discovery. Stop each process
with Ctrl+C. Restart Vite when changing its backend port.

The legacy development layout also used 9875 for a separate Compose
instance mapped to container port 9876 and 9878 for Zudoku documentation.
This checkout has neither service. Both ports stay free. To use an existing
VM forward for the embedded reader, the forward must reach guest loopback
on 9876 and preserve the loopback Host and Origin. Keep it private.

## Embedded build

From the repository root run

```sh
(cd src-web && npm ci --ignore-scripts && npm run build)
cargo build --locked -p akuna
python3 build/scripts/smoke-local.py target/debug/akuna
```

Run the rebuilt executable with `serve` or `serve --snapshot` in a disposable
project and open the printed `/web` URL. Repeat `npm run build` in this folder
and rebuild the app after UI changes.

Commit sources, the npm lockfile and generated assets in
`src-crates/app/src/serve/web/` together. CI rebuilds and checks for drift.
Cargo and Nix package the committed files without invoking npm. The initial
frontend install needs registry access or a populated npm cache. Bundled
license notices are available at `/web/licenses`.

The header and favicon share `/web/app.svg`. Vite emits the original
`assets/icon-gradient.svg` unchanged. The legacy web menu and favicon used
the same asset at `src-web/static/icon-gradient.svg` in revision `fa0b752`.
