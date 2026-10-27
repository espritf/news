use crate::ollama;
use anyhow::Result;

pub fn summarize(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_SUMMARIZER_MODEL").unwrap_or_else(|_| "summarizer".to_owned());
    ollama::generate(&model, text)
}
