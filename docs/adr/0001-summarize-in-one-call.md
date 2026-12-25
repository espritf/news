# 1. Summarize non-English content in one call

Date: 2026-12-28

Status: Accepted

## Context

The `transform` pipeline of the aggregator had these steps for a non-English article:

1. Translate the title and the full content to English (`/translate`).
2. Summarize the English content in at most 150 words (`/summarize`).

Ollama runs on the CPU (Intel i7-6500U, no GPU). Output generation is the slowest
part. A full translation generates approximately as many tokens as the article has.
For item 10 (22,516 characters, Romanian), the translation took more than
1200 seconds. The client timed out and the `transform` run stopped.

We compared the two calls with one call that summarizes the original article in
English. The benchmark is `transformer/src/ollama/bench.rs` (`make bench`):

| article      | chars | translate | summarize | two calls | one call | speedup |
|--------------|-------|-----------|-----------|-----------|----------|---------|
| item-27 (ro) | 2142  | 98s       | 50s       | 148s      | 60s      | 2.5x    |
| item-4 (ru)  | 2470  | 129s      | 49s       | 177s      | 63s      | 2.8x    |
| item-1 (ru)  | 6096  | 315s      | 80s       | 395s      | 99s      | 4.0x    |

The time of one call increases slowly with the article length. The time of the
translation increases quickly. The summaries from one call have the same key
facts, names, numbers and dates as the summaries from two calls.

## Decision

The summarizer model accepts an article in any language (title on the first line,
then a blank line, then the content). It writes a simpler English title and an
English summary (`transformer/Modelfile.summarizer`).

The translator translates the title and the content in one call only if the
content is short (200 words or less, `SUMMARY_MIN_WORDS`). The summarizer does not
change short content, so it must be in English after translation.

The translator does not translate an item with long content. The summarizer makes
the English title and summary of the original in one call.

## Consequences

- A long non-English article needs one call (title and summary) instead of
  two long calls. The 1200 seconds timeout is not a problem for the articles that
  we have now.
- A long article has no row in `translations`. `transformer::restore` puts the
  summary title and content on top of the original, so the publisher and the
  narrator get English text.
- A full English translation of a long article is not available. If we need it
  later, we must add the translation again.
- After you change `Modelfile.summarizer`, you must create the model again:
  `ollama rm summarizer && make create-summarizer`.
