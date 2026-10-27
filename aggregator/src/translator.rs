use crate::ollama;
use anyhow::Result;

pub fn translate(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_TRANSLATOR_MODEL").unwrap_or_else(|_| "translator".to_owned());
    ollama::generate(&model, text)
}
