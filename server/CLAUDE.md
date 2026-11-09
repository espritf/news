# server

Axum HTTP API (crate name `news`) backed by SQLite: stores news items (`POST /news`) and
lists them by publish date (`GET /news`). Stores narrated news as one MP3 for each day (`PUT /audio/<date>`)
in AUDIO_DIR, lists the dates (`GET /audio`) and serves the files (`GET /audio/<date>`).

## Project tree

```
server/
├── Cargo.toml             # Crate manifest (axum, diesel-async/sqlite, utoipa, ...)
├── Makefile                # DB/task shortcuts via sqlite3+diesel (create/clean/drop/redo/show)
├── devenv.nix               # devenv shell: rust toolchain, sqlite
├── devenv.lock               # Locked devenv/nix inputs
├── diesel.toml                # Diesel CLI config (schema output path, migrations dir)
├── .env                        # Local environment vars (DATABASE_URL, NEWS_API_TOKEN, ...)
├── .nvim.lua                    # Neovim project-local config (enables rust_analyzer)
├── migrations/                   # Diesel SQL migrations for the SQLite schema
│   ├── .keep
│   └── 2026-11-09-130000-0000_create_news/ # Creates news table (title, pub_date, sources, content)
└── src/
    ├── lib.rs              # Library root
    ├── main.rs             # Axum server entrypoint: loads env, builds AppState, wires routes/CORS/Swagger
    ├── app.rs              # AppState + NewsRepository trait (automock)
    ├── audio.rs            # Routes for the daily MP3 files in AUDIO_DIR: upload (auth), list, download (range requests)
    ├── pool.rs             # diesel-async deadpool SQLite connection pool
    ├── schema.rs           # Diesel-generated schema (news) — do not hand-edit
    ├── schema.patch        # Applied by diesel print-schema: maps news.sources to Json
    └── news/
        ├── mod.rs          # Re-exports the news submodules
        ├── handlers.rs     # HTTP handlers + OpenAPI/Swagger docs for GET/POST /news
        ├── model.rs        # News/NewsInput/NewsData/QueryParams types
        ├── publisher.rs    # Publishes a news item
        ├── repository.rs   # NewsRepositoryImpl: diesel-async queries against SQLite
        └── security.rs     # Auth middleware checking the `auth` header against the API token
```
