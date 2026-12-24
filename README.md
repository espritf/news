# news

A pipeline that collects news from RSS/HTML sources, deduplicates, translates and summarizes
them, publishes them through an API, and serves them to a web client with a daily audio
narration.

```
aggregator  ──fetch──────▶  sources.toml (RSS/HTML)  ──▶  SQLite (var/aggregator.db)
    ├──transform──▶  transformer (Ollama): embed, deduplicate, translate, summarize
    ├──publish────▶  POST /news, or POST /news/:id/sources for a duplicate
    └──narrate────▶  read-md + ffmpeg  ──▶  PUT /audio/:date

server  ──▶  SQLite (news.db) + var/audio  ──▶  GET /news, GET /audio
client  ──▶  lists news by day, plays the audio of each day
```

### Components

- **[aggregator](aggregator)** — Rust CLI. `transform` embeds each item (kind `similarity`)
  and compares it with the items of the last 2 days. If the cosine similarity is equal to or
  more than `DUPLICATE_THRESHOLD`, the item is a duplicate: it is not translated or
  summarized, and `publish` adds its link as a source of the original news item.
- **[transformer](transformer)** — Stateless Axum service over local
  [Ollama](https://ollama.ai) models. Prometheus metrics at `GET /metrics`.
- **[server](server)** — Axum API server backed by SQLite.
- **[client](client)** — Svelte + Vite frontend.

### Getting started

`devenv shell` gives one shell for all components. `devenv up` starts the transformer,
server, client and Prometheus (`http://localhost:9090`). It does not start Ollama: run it
on `localhost:11434`.

```sh
cd transformer && make build   # create the Ollama models, pull embeddinggemma
cd server && make create       # run diesel migrations
cd aggregator && make create   # run diesel migrations
cd client && bun install && bun run dev

cd aggregator
cargo run -- fetch       # collect news from sources.toml
cargo run -- transform   # embed, mark duplicates, translate, summarize
cargo run -- publish     # publish items, add duplicates as sources
cargo run -- narrate     # speak today's news, upload the MP3 (needs read-md, ffmpeg)
```

Each component reads its config from `.env`. Put secrets (`NEWS_API_TOKEN`) in a gitignored
`.env.local`. Optional aggregator settings:

- `DUPLICATE_THRESHOLD` — default `0.85`. `transform` logs the best match of each item, use
  it to tune the threshold.
- `SUMMARY_MIN_WORDS` — summarize content with more words than this (default `200`).

### API

Server (OpenAPI docs at `http://localhost:3000/swagger-ui`):

- `GET /news?limit=` — list news, most recent first (default limit `100`).
- `POST /news` — publish a news item (`title`, `content`, `pub_date`, `sources`).
- `POST /news/:id/sources` — add a source to a news item (`source`).
- `GET /audio` — list the dates that have audio, newest first.
- `GET|PUT /audio/:date` — download or upload the MP3 of a day (max 100 MB).
- `GET /readyz` — readiness check.

`POST` and `PUT` routes require an `auth` header that matches `NEWS_API_TOKEN`.

Transformer (OpenAPI docs at `http://localhost:3001/swagger-ui`):

- `POST /translate`, `POST /summarize` — `{"text": "..."}` → `{"text": "..."}`.
- `POST /embed` — `{"text": "...", "kind": "document" | "query" | "similarity", "title": "..."}`
  → `{"vector": [...]}`. The service adds the embeddinggemma prompt prefix for the kind.
  `title` is optional and only `document` uses it. Use `document` with `query` for search,
  and `similarity` to compare two texts.
