# client

Svelte + Vite frontend that fetches published news items from the `server` API, groups them by day, and renders them as read/listen cards.

## Project tree

```
client/
├── package.json           # Deps (svelte, vite, pico css, fontawesome) and dev/build/preview scripts
├── package-lock.json       # npm lockfile
├── bun.lockb                # Bun lockfile
├── vite.config.js          # Vite + svelte plugin config; dev server bound to 0.0.0.0:80
├── svelte.config.js        # Enables vitePreprocess (SCSS/TS in .svelte files)
├── jsconfig.json           # JS type-checking config (checkJs) for editor/LSP support
├── index.html              # Vite entry HTML, mounts #app and loads src/main.js
├── .env                    # VITE_API_URL pointing at the news server API
├── .nvim.lua               # Neovim LSP config (svelte, ts_ls, cssls, html, jsonls)
├── README.md               # Stock create-vite Svelte template README
└── src/
    ├── main.js             # App bootstrap: loads pico/fontawesome CSS + app.scss, mounts App
    ├── App.svelte          # Root component: fetches /news and /audio, groups items by day, renders list with a player for each day
    ├── Logo.svelte         # Inline SVG brand logo (film-reel style mark)
    ├── app.scss            # Site styling on top of Pico CSS (fonts, card/article layout, round buttons)
    └── vite-env.d.ts        # Ambient type references for svelte/vite client types
```
