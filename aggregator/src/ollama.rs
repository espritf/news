use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct Request<'a> {
    model: &'a str,
    prompt: &'a str,
    stream: bool,
}

#[derive(Deserialize)]
struct Response {
    response: String,
}

// send a prompt to the local Ollama /api/generate endpoint and return the reply
#[tracing::instrument(skip(prompt), fields(prompt_len = prompt.len()))]
pub fn generate(model: &str, prompt: &str) -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Some(Duration::new(1200, 0)))
        .build()?;
    let endpoint = std::env::var("OLLAMA_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:11433/api/generate".to_owned());

    let res = client
        .post(&endpoint)
        .json(&Request { model, prompt, stream: false })
        .send()?;

    if !res.status().is_success() {
        return Err(anyhow::anyhow!("Ollama model {} failed. Server responded with {}", model, res.status()));
    }

    Ok(res.json::<Response>()?.response.trim().to_owned())
}
