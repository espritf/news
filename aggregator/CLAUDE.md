# aggregator

Rust CLI that fetches news from RSS/HTML sources, extracts article content, translates, summarizes and embeds items with the [transformer](../transformer) service, and publishes them to a remote news API.

## Project tree

```
aggregator/
├── Cargo.toml            # Crate manifest (diesel/sqlite, reqwest, rss, scraper, readability, etc.)
├── diesel.toml           # Diesel CLI config (schema output path, migrations dir)
├── Makefile              # DB/task shortcuts (create/clean/drop/show)
├── .env                  # Local environment vars (DATABASE_URL, API endpoint/token, TRANSFORMER_ENDPOINT, ...)
├── .nvim.lua             # Neovim project-local config
├── migrations/           # Diesel SQL migrations for the sqlite schema
│   ├── 2023-12-11-100421_create_news/     # Initial channels/items tables
│   ├── 2026-09-03-191157-0000_add_content_to_items/  # Adds items.content column
│   ├── 2026-10-27-142422-0000_create_transformations/  # Per-item transformation results (translation, ...)
│   ├── 2026-10-27-190419-0000_add_transformed_at_to_items/  # Marks items that went through the pipeline
│   ├── 2026-10-29-180000-0000_split_transformations/  # One table for each step: translations, summaries (no title)
│   ├── 2026-10-29-200000-0000_add_lang_to_translations/  # Stores the target language of each translation
│   ├── 2026-11-09-120000-0000_create_embeddings/  # Embedding vector of each item (f32 LE blob)
│   ├── 2026-11-13-120000-0000_add_duplicate_of_to_items/  # Marks a duplicate with the id of the item it duplicates
│   ├── 2026-11-17-120000-0000_mark_sent_duplicates/  # Gives each sent duplicate the published_id of its original
│   ├── 2026-11-17-120100-0000_delete_embeddings/  # Deletes old vectors (translated text, no prompt prefix)
│   └── 2026-12-24-120000-0000_add_title_to_summaries/  # Simpler title made with the summary (null for older summaries)
└── src/
    ├── main.rs           # CLI entrypoint (clap): `fetch`, `transform`, `publish` and `narrate` subcommands, loads sources.toml
    ├── schema.rs          # Diesel-generated schema (channels, items tables) — do not hand-edit
    ├── error.rs           # `IsRequired` helper trait: Option -> Result with a descriptive error
    ├── transformer_client.rs # Calls the transformer service: /translate, /summarize, /embed
    ├── translator.rs      # Translates the title and content to English in one call (title on the first line, then a blank line, then the content); skips an item that the summarizer summarizes
    ├── summarizer.rs      # Makes a simpler English title and an English summary of an item in any language in one call (same line format as the translation; only content longer than 200 words, override with SUMMARY_MIN_WORDS)
    ├── embedder.rs        # Embeds the original title and content (kind=similarity, title and content in one text) with the transformer service, skips an item that has an embedding
    ├── transformer.rs     # `transform` subcommand: embeds each item, deduplicates it, then translates and summarizes canonical items; stores each applied step in its own table (`translations`, `summaries`, `embeddings`); a duplicate gets duplicate_of and transformed_at only
    ├── deduplicator.rs    # Compares an embedding with canonical items of the last DUPLICATE_WINDOW_DAYS (published or not, and items of the same run); a duplicate has cosine similarity >= DUPLICATE_THRESHOLD
    ├── publisher.rs       # Publishes transformed items (summary title and summary; older items without a summary: translation, else the original), POSTs to NEWS_API_ENDPOINT; a duplicate is not published: when its original is published, its link is added to the sources of that news (POST NEWS_API_ENDPOINT/<id>/sources) and the duplicate gets the published_id of its original
    ├── narrator.rs        # `narrate` subcommand: loads today's published news from sqlite, speaks each item with `read-md` into var/audio/<date>/, joins the parts with pauses (ffmpeg), PUTs the MP3 to NEWS_AUDIO_ENDPOINT/<date>
    └── collector/
        ├── mod.rs         # Orchestrates fetch-per-source + upsert channels/items into sqlite
        ├── content.rs     # Downloads an article page and extracts readable body text
        └── sources/
            ├── mod.rs     # Shared Config/Channel/Item types; dispatches to rss or html fetcher
            ├── rss.rs     # RSS feed source: parses feed, hashes guids, builds Channel/Item data
            └── html.rs    # Generic HTML-scraping source driven by CSS-selector config
```
