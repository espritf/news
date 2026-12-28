// Compares two ways to get an English summary of a foreign article:
// - two calls: translate the full article, then summarize the translation
// - one call: summarize the article in English with the digester model
// Needs a running Ollama with the models from `make bench`. Run with `make bench`.

use super::Ollama;
use std::time::{Duration, Instant};

const FIXTURES: [(&str, &str); 3] = [
    ("item-27 (ro)", include_str!("fixtures/item-27.txt")),
    ("item-4 (ru)", include_str!("fixtures/item-4.txt")),
    ("item-1 (ru)", include_str!("fixtures/item-1.txt")),
];

fn ollama() -> Ollama {
    let host = std::env::var("OLLAMA_ENDPOINT").unwrap_or_else(|_| "http://localhost:11434".to_owned());
    Ollama::new(host, "translator".to_owned(), "summarizer".to_owned(), String::new()).unwrap()
}

async fn timed(ollama: &Ollama, model: &str, prompt: &str) -> (String, Duration) {
    let start = Instant::now();
    let text = ollama.generate(model, prompt).await.unwrap();
    (text, start.elapsed())
}

#[tokio::test]
#[ignore]
async fn bench() {
    let ollama = ollama();

    // load each model once, so load time is not measured
    for model in ["translator", "summarizer", "digester"] {
        timed(&ollama, model, "Bună ziua").await;
    }

    let mut rows = Vec::new();
    for (name, text) in FIXTURES {
        let (translation, translate) = timed(&ollama, "translator", text).await;
        let (summary, summarize) = timed(&ollama, "summarizer", &translation).await;
        let (digest, digest_time) = timed(&ollama, "digester", text).await;

        println!("\n=== {name}: two calls ===\n{summary}\n\n=== {name}: one call ===\n{digest}");
        rows.push((name, text.chars().count(), translate, summarize, digest_time));
    }

    println!("\n| article | chars | translate | summarize | two calls | one call | speedup |");
    println!("|---|---|---|---|---|---|---|");
    for (name, chars, translate, summarize, digest) in rows {
        let two = translate + summarize;
        println!(
            "| {name} | {chars} | {:.0}s | {:.0}s | {:.0}s | {:.0}s | {:.1}x |",
            translate.as_secs_f64(),
            summarize.as_secs_f64(),
            two.as_secs_f64(),
            digest.as_secs_f64(),
            two.as_secs_f64() / digest.as_secs_f64(),
        );
    }
}
