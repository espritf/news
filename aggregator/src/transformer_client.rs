use anyhow::Result;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Serialize)]
struct Text<'a> {
    text: &'a str,
}

#[derive(Serialize)]
struct Embed<'a> {
    text: &'a str,
    kind: &'a str,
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
    Ok(post::<TextResponse>("translate", &Text { text })?.text)
}

// make an English title and summary of an article in any language (title on the first line)
pub fn summarize(text: &str) -> Result<String> {
    Ok(post::<TextResponse>("summarize", &Text { text })?.text)
}

// embed text for comparison with other texts (kind=similarity) with the transformer service
pub fn embed(text: &str) -> Result<Vec<f32>> {
    Ok(post::<VectorResponse>("embed", &Embed { text, kind: "similarity" })?.vector)
}

#[tracing::instrument(skip(body))]
fn post<T: DeserializeOwned>(path: &str, body: &impl Serialize) -> Result<T> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Some(Duration::new(1200, 0)))
        .build()?;
    let host = std::env::var("TRANSFORMER_ENDPOINT").unwrap_or_else(|_| "http://localhost:3001".to_owned());

    let res = client.post(format!("{}/{}", host, path)).json(body).send()?;

    if !res.status().is_success() {
        let status = res.status();
        return Err(anyhow::anyhow!("Transformer /{} failed with {}: {}", path, status, res.text()?));
    }

    Ok(res.json()?)
}
