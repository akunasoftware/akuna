import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

const backendPort = Number(process.env.AKUNA_DEV_BACKEND_PORT ?? 9876)
const target = 'http://127.0.0.1:' + backendPort

export default defineConfig(({ command }) => ({
  base: command === 'build' ? '/web/' : '/',
  plugins: [svelte(), {
    name: 'loopback-reader',
    apply: 'serve',
    configResolved({ server }) {
      if (server.host !== '127.0.0.1') throw Error('Reader development requires loopback')
      if (!Number.isInteger(backendPort) || backendPort < 1 || backendPort > 65535) throw Error('Invalid AKUNA_DEV_BACKEND_PORT')
      if (server.port === backendPort) throw Error('Reader and backend ports must differ')
    },
  }],
  server: command === 'serve' ? {
    host: '127.0.0.1',
    port: 9877,
    strictPort: true,
    cors: false,
    fs: { allow: ['.', '../assets/icon-gradient.svg'] },
    proxy: {
      '^/(health|web/(settings[.]json|app[.]svg)|api/(spaces|index/(directory|files|text|search)|live/(directory|file)))([?]|$)': {
        target,
        changeOrigin: true,
        // Validate the incoming authority before forwarding as same-origin.
        bypass(req) {
          const { host, origin } = req.headers
          const port = req.socket.localPort
          if (host !== '127.0.0.1:' + port && host !== 'localhost:' + port) return false
          if (origin !== undefined && origin !== 'http://' + host) return false
          if (req.method !== (req.url === '/api/index/search' ? 'POST' : 'GET')) return false
          if (origin) req.headers.origin = target
        },
      },
    },
  } : undefined,
  build: {
    outDir: '../src-crates/app/src/serve/web',
    emptyOutDir: false,
    license: { fileName: 'licenses.md' },
    rolldownOptions: {
      input: 'main.js',
      output: {
        entryFileNames: 'app.js',
        assetFileNames: 'app.[ext]',
        minify: { codegen: { removeWhitespace: false } },
      },
    },
  },
}))
