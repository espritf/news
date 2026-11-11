# transformer

Stateless Axum HTTP service that transforms news text with local Ollama models. The aggregator
calls it for each step of its `transform` pipeline. The service does not store data.

## API

All endpoints accept `{"text": "..."}`. On a model failure they return `502` with `{"error": "..."}`.

- `POST /translate` translates the text to English. Returns `{"text": "..."}`.
- `POST /summarize` summarizes English text. Returns `{"text": "..."}`.
- `POST /embed` embeds the text. Returns `{"vector": [f32, ...]}`.

## Project tree

```
transformer/
├── Cargo.toml            # Crate manifest (axum, tokio, async reqwest)
├── devenv.nix            # devenv shell: rust toolchain, ollama process on 127.0.0.1:11433
├── devenv.lock           # Locked devenv/nix inputs
├── Makefile              # Creates the Ollama models (create-translator, create-summarizer, create-embedder, build)
├── Modelfile             # Ollama model definition for the translator (gemma-based, EN-only output)
├── Modelfile.summarizer  # Ollama model definition for the summarizer (gemma4, max 150 words)
├── .env                  # Local environment vars (TRANSFORMER_ADDR, OLLAMA_ENDPOINT, OLLAMA_*_MODEL)
└── src/
    ├── main.rs           # Server entrypoint: loads env, routes and handlers for /translate, /summarize, /embed
    └── ollama.rs         # Async client for the Ollama /api/generate and /api/embed endpoints
```
