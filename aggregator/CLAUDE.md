# aggregator

Rust CLI that fetches news from RSS/HTML sources, extracts article content, translates non-English items via a local Ollama model, and publishes them to a remote news API.

## Project tree

```
aggregator/
├── Cargo.toml            # Crate manifest (diesel/sqlite, reqwest, rss, scraper, readability, etc.)
├── diesel.toml           # Diesel CLI config (schema output path, migrations dir)
├── devenv.nix            # devenv shell: rust toolchain, sqlite, diesel-cli, ollama process
├── devenv.lock           # Locked devenv/nix inputs
├── Makefile              # DB/task shortcuts (create/clean/drop/show, create-translator, create-summarizer, create-embedder)
├── Modelfile             # Ollama model definition for the translator (gemma-based, EN-only output)
├── Modelfile.summarizer  # Ollama model definition for the summarizer (gemma4, max 150 words)
├── .env                  # Local environment vars (DATABASE_URL, API endpoint/token, ...)
├── .nvim.lua             # Neovim project-local config
├── migrations/           # Diesel SQL migrations for the sqlite schema
│   ├── 2023-12-11-100421_create_news/     # Initial channels/items tables
│   ├── 2026-09-03-191157-0000_add_content_to_items/  # Adds items.content column
│   ├── 2026-10-27-142422-0000_create_transformations/  # Per-item transformation results (translation, ...)
│   ├── 2026-10-27-190419-0000_add_transformed_at_to_items/  # Marks items that went through the pipeline
│   ├── 2026-10-29-180000-0000_split_transformations/  # One table for each step: translations, summaries (no title)
│   ├── 2026-10-29-200000-0000_add_lang_to_translations/  # Stores the target language of each translation
│   └── 2026-11-09-120000-0000_create_embeddings/  # Embedding vector of each item (f32 LE blob)
└── src/
    ├── main.rs           # CLI entrypoint (clap): `fetch`, `transform`, `publish` and `narrate` subcommands, loads sources.toml
    ├── schema.rs          # Diesel-generated schema (channels, items tables) — do not hand-edit
    ├── error.rs           # `IsRequired` helper trait: Option -> Result with a descriptive error
    ├── ollama.rs          # Calls a model on the local Ollama /api/generate and /api/embed endpoints
    ├── translator.rs      # Translates text to English with the translator model
    ├── summarizer.rs      # Summarizes text with the summarizer model
    ├── embedder.rs        # Embeds title + content (summary) with the embedder model (embeddinggemma)
    ├── transformer.rs     # `transform` subcommand: runs a pipeline of conditional steps (translate, summarize, embed), stores each applied step in its own table (`translations`, `summaries`, `embeddings`)
    ├── publisher.rs       # Publishes transformed items (summary, else translation, else the original), POSTs to NEWS_API_ENDPOINT
    ├── narrator.rs        # `narrate` subcommand: loads today's published news from sqlite, speaks each item with `read-md` into var/audio/<date>/, joins the parts with pauses (ffmpeg), PUTs the MP3 to NEWS_AUDIO_ENDPOINT/<date>
    └── collector/
        ├── mod.rs         # Orchestrates fetch-per-source + upsert channels/items into sqlite
        ├── content.rs     # Downloads an article page and extracts readable body text
        └── sources/
            ├── mod.rs     # Shared Config/Channel/Item types; dispatches to rss or html fetcher
            ├── rss.rs     # RSS feed source: parses feed, hashes guids, builds Channel/Item data
            └── html.rs    # Generic HTML-scraping source driven by CSS-selector config
```
