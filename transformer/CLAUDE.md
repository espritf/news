# transformer

Stateless Axum HTTP service that transforms news text with local Ollama models. The aggregator
calls it for each step of its `transform` pipeline. The service does not store data.

## API

All `POST` endpoints accept `{"text": "..."}`. On a model failure they return `502` with `{"error": "..."}`.

- `POST /translate` translates the text to English. Returns `{"text": "..."}`.
- `POST /summarize` summarizes English text. Returns `{"text": "..."}`.
- `POST /embed` embeds the text. Returns `{"vector": [f32, ...]}`.
- `GET /metrics` returns Prometheus metrics: `transformer_span_duration_seconds` for each
  `#[tracing::instrument]` function.

## Project tree

```
transformer/
├── Cargo.toml            # Crate manifest (axum, tokio, async reqwest)
├── Makefile              # Creates the Ollama models (create-*, build) and runs the benchmark (bench)
├── Modelfile             # Ollama model definition for the translator (gemma-based, EN-only output)
├── Modelfile.summarizer  # Ollama model definition for the summarizer (gemma4, max 150 words)
├── Modelfile.digester    # Ollama model definition that summarizes an article in any language in English (benchmark only)
├── .env                  # Local environment vars (TRANSFORMER_ADDR, OLLAMA_ENDPOINT, OLLAMA_*_MODEL)
└── src/
    ├── main.rs           # Server entrypoint: loads env, routes and handlers for /translate, /summarize, /embed, /metrics
    ├── ollama.rs         # Async Ollama client: translate, summarize and embed with the configured models
    ├── ollama/
    │   ├── bench.rs      # Ignored test: time of translate + summarize against one digester call
    │   └── fixtures/     # Sample non-English articles from the aggregator database
    └── span_metrics.rs   # Tracing layer that records span durations as Prometheus histograms
```
