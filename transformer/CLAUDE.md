# transformer

Stateless Axum HTTP service that transforms news text with local Ollama models. The aggregator
calls it for each step of its `transform` pipeline. The service does not store data.

## API

The OpenAPI specification is generated from the `utoipa` annotations in `src/main.rs`.

All `POST` endpoints accept `{"text": "..."}`. On a model failure they return `502` with `{"error": "..."}`.

- `POST /translate` translates the text to English. Returns `{"text": "..."}`.
- `POST /summarize` summarizes text in any language in English. Returns `{"text": "..."}`.
- `POST /embed` also accepts `"kind": "document" | "query" | "similarity"` and an optional `"title"`. It embeds the text with the embeddinggemma prompt prefix of the kind (`title: {title or none} | text: {text}`, `task: search result | query: {text}` or `task: sentence similarity | query: {text}`). Returns `{"vector": [f32, ...]}`.
- `GET /metrics` returns Prometheus metrics: `transformer_span_duration_seconds` for each
  `#[tracing::instrument]` function.
- `GET /api-docs/openapi.json` returns the OpenAPI specification. `GET /swagger-ui` shows it in Swagger UI.
- `GET /readyz` returns `ok`. Use it as the readiness probe.

## Project tree

```
transformer/
├── Cargo.toml            # Crate manifest (axum, tokio, async reqwest, utoipa, utoipa-swagger-ui)
├── Makefile              # Creates the Ollama models (create-*, build) and runs the benchmark (bench)
├── Modelfile             # Ollama model definition for the translator (gemma-based, EN-only output)
├── Modelfile.summarizer  # Ollama model definition for the summarizer (gemma4, any input language, English output: simpler title and max 150 words)
├── .env                  # Local environment vars (TRANSFORMER_ADDR, OLLAMA_ENDPOINT, OLLAMA_*_MODEL)
└── src/
    ├── main.rs           # Server entrypoint: loads env, routes and handlers for /translate, /summarize, /embed, /metrics, /swagger-ui; OpenAPI docs
    ├── ollama.rs         # Async Ollama client: translate, summarize and embed (with prompt prefixes) with the configured models
    ├── ollama/
    │   ├── bench.rs      # Ignored test: time of translate + summarize against one summarize call
    │   └── fixtures/     # Sample non-English articles from the aggregator database
    └── span_metrics.rs   # Tracing layer that records span durations as Prometheus histograms
```
