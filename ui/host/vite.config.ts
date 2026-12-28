/// <reference types="vitest/config" />
import { fileURLToPath } from 'node:url'
import { defineConfig, type Plugin } from 'vite'
import react from '@vitejs/plugin-react'
import tailwindcss from '@tailwindcss/vite'

// In development the app opens from Vite (http://127.0.0.1:5173, HMR) and the API calls are
// forwarded to the Mosaikit server on :47080. In xtask/mosaikit.dev.toml url points to
// :5173, so the UIs of the plugins accept being embedded from here.
// A second instance (`cargo xtask dev --instance`) sets MOSAIKIT_DEV_VITE_PORT and MOSAIKIT_DEV_SERVER_PORT.
const vitePort = Number(process.env.MOSAIKIT_DEV_VITE_PORT ?? 5173)
const serverPort = Number(process.env.MOSAIKIT_DEV_SERVER_PORT ?? 47080)
// With a landing page (`[brand] landing`) and two or more tenants the server answers `/` with it, and the shell is at
// `/app/`, as in production: one address for both. Vite asks the server at `/`; a landing is passed on, anything else is
// the shell. `/app/...` is the shell.
function landing(): Plugin {
  const server = `http://127.0.0.1:${serverPort}`
  return {
    name: 'mosaikit-landing',
    configureServer(vite) {
      vite.middlewares.use(async (req, res, next) => {
        const url = req.url ?? '/'
        if (/^\/app(\/|$|\?|#)/.test(url)) {
          req.url = url.replace(/^\/app/, '') || '/'
          if (req.url.startsWith('?')) req.url = `/${req.url}`
          return next()
        }
        const path = url.split('?')[0]
        if (path !== '/' && path !== '/index.html' && path !== '/picker.js' && !path.startsWith('/landing/')) return next()
        try {
          const r = await fetch(`${server}${path}`)
          const type = r.headers.get('content-type') ?? ''
          const body = Buffer.from(await r.arrayBuffer())
          // `/` is the landing only when the server says so; its files and the picker always are
          if (r.ok && (path !== '/' && path !== '/index.html' ? true : body.includes('mosaikit-tenant-picker'))) {
            res.setHeader('content-type', type)
            res.end(body)
            return
          }
        } catch {
          /* the server is not up yet: the shell */
        }
        next()
      })
    },
  }
}

export default defineConfig({
  // relative paths: the app can be served under a base path (url = ".../mosaikit")
  base: './',
  plugins: [landing(), react(), tailwindcss()],
  // «@/» for the shadcn/ui components of the shell
  resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
  server: {
    host: '127.0.0.1',
    port: vitePort,
    strictPort: true,
    // the proxy must forward the preflight of /api/run/* (a page with no origin calls it): the server answers CORS itself
    cors: false,
    proxy: {
      '/api': { target: `http://127.0.0.1:${serverPort}`, changeOrigin: false },
      '/brand': { target: `http://127.0.0.1:${serverPort}`, changeOrigin: false },
    },
  },
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: true,
  },
  test: { environment: 'happy-dom' },
})
