# server

Axum HTTP API (crate name `news`) backed by Postgres: stores news items (`POST /news`) and
lists them by publish date (`GET /news`).

## Project tree

```
server/
├── Cargo.toml             # Crate manifest (axum, diesel-async/postgres, utoipa, ...)
├── Makefile                # DB/task shortcuts via psql+diesel (create/clean/drop/redo/show)
├── devenv.nix               # devenv shell: rust toolchain, postgres+pgvector
├── devenv.lock               # Locked devenv/nix inputs
├── diesel.toml                # Diesel CLI config (schema output path, migrations dir)
├── .env                        # Local environment vars (DATABASE_URL, NEWS_API_TOKEN, ...)
├── .nvim.lua                    # Neovim project-local config (enables rust_analyzer)
├── migrations/                   # Diesel SQL migrations for the postgres schema
│   ├── .keep
│   ├── 00000000000000_diesel_initial_setup/           # Diesel's updated_at trigger helper functions
│   ├── 2023-12-11-100421_create_news/                 # Creates news table (title, pub_date, sources, title_v embedding)
│   ├── 2026-09-03-195350-0000_add_news_content/       # Adds news.content column
│   ├── 2026-09-04-140221-0000_create_news_chunks/     # Creates news_chunks table for per-chunk embeddings
│   ├── 2026-09-04-143114-0000_drop_news_title_v/      # Drops the now-unused news.title_v column
│   ├── 2026-09-04-145346-0000_resize_chunk_v_to_1024/ # Resizes chunk_v to vector(1024) for the new embedding model
│   ├── 2026-10-15-120000-0000_create_embedding_jobs/  # Creates embedding_jobs queue (retries, leases) + backfill
│   └── 2026-11-09-120000-0000_drop_embeddings/        # Drops embedding_jobs and news_chunks
└── src/
    ├── lib.rs              # Library root
    ├── main.rs             # Axum server entrypoint: loads env, builds AppState, wires routes/CORS/Swagger
    ├── app.rs              # AppState + NewsRepository trait (automock)
    ├── pool.rs             # diesel-async deadpool Postgres connection pool
    ├── schema.rs           # Diesel-generated schema (news) — do not hand-edit
    └── news/
        ├── mod.rs          # Re-exports the news submodules
        ├── handlers.rs     # HTTP handlers + OpenAPI/Swagger docs for GET/POST /news
        ├── model.rs        # News/NewsInput/NewsData/QueryParams types
        ├── publisher.rs    # Publishes a news item
        ├── repository.rs   # NewsRepositoryImpl: diesel-async queries against Postgres
        └── security.rs     # Auth middleware checking the `auth` header against the API token
```
