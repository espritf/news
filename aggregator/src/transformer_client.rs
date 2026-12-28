use anyhow::Result;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct Text<'a> {
    text: &'a str,
}

#[derive(Deserialize)]
struct TextResponse {
    text: String,
}

#[derive(Deserialize)]
struct VectorResponse {
    vector: Vec<f32>,
}

// translate text to English with the transformer service
pub fn translate(text: &str) -> Result<String> {
    Ok(post::<TextResponse>("translate", text)?.text)
}

// summarize text in any language in English with the transformer service
pub fn summarize(text: &str) -> Result<String> {
    Ok(post::<TextResponse>("summarize", text)?.text)
}

// embed text with the transformer service
pub fn embed(text: &str) -> Result<Vec<f32>> {
    Ok(post::<VectorResponse>("embed", text)?.vector)
}

#[tracing::instrument(skip(text), fields(text_len = text.len()))]
fn post<T: DeserializeOwned>(path: &str, text: &str) -> Result<T> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Some(Duration::new(1200, 0)))
        .build()?;
    let host = std::env::var("TRANSFORMER_ENDPOINT").unwrap_or_else(|_| "http://localhost:3001".to_owned());

    let res = client.post(format!("{}/{}", host, path)).json(&Text { text }).send()?;

    if !res.status().is_success() {
        let status = res.status();
        return Err(anyhow::anyhow!("Transformer /{} failed with {}: {}", path, status, res.text()?));
    }

    Ok(res.json()?)
}
