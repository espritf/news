use anyhow::Result;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct GenerateRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    stream: bool,
    think: bool,
}

#[derive(Deserialize)]
struct GenerateResponse {
    response: String,
    done_reason: Option<String>,
}

#[derive(Serialize)]
struct EmbedRequest<'a> {
    model: &'a str,
    input: &'a str,
}

#[derive(Deserialize)]
struct EmbedResponse {
    embeddings: Vec<Vec<f32>>,
}

// send a prompt to the local Ollama /api/generate endpoint and return the reply
#[tracing::instrument(skip(prompt), fields(prompt_len = prompt.len()))]
pub fn generate(model: &str, prompt: &str) -> Result<String> {
    let res: GenerateResponse =
        post("generate", model, &GenerateRequest { model, prompt, stream: false, think: false })?;
    if res.done_reason.as_deref() != Some("stop") {
        return Err(anyhow::anyhow!("Ollama model {} stopped early: {:?}", model, res.done_reason));
    }
    let response = res.response.trim();
    if response.is_empty() {
        return Err(anyhow::anyhow!("Ollama model {} returned an empty response", model));
    }
    Ok(response.to_owned())
}

// send a text to the local Ollama /api/embed endpoint and return its embedding
#[tracing::instrument(skip(input), fields(input_len = input.len()))]
pub fn embed(model: &str, input: &str) -> Result<Vec<f32>> {
    let res: EmbedResponse = post("embed", model, &EmbedRequest { model, input })?;
    res.embeddings
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("Ollama model {} returned no embedding", model))
}

fn post<T: DeserializeOwned>(path: &str, model: &str, body: &impl Serialize) -> Result<T> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Some(Duration::new(1200, 0)))
        .build()?;
    let host = std::env::var("OLLAMA_ENDPOINT").unwrap_or_else(|_| "http://localhost:11433".to_owned());

    let res = client.post(format!("{}/api/{}", host, path)).json(body).send()?;

    if !res.status().is_success() {
        return Err(anyhow::anyhow!("Ollama model {} failed. Server responded with {}", model, res.status()));
    }

    Ok(res.json()?)
}
