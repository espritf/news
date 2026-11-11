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

#[derive(Clone)]
pub struct Ollama {
    client: reqwest::Client,
    host: String,
}

impl Ollama {
    pub fn new(host: String) -> Result<Self> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(1200)).build()?;
        Ok(Self { client, host })
    }

    // send a prompt to the Ollama /api/generate endpoint and return the reply
    #[tracing::instrument(skip(self, prompt), fields(prompt_len = prompt.len()))]
    pub async fn generate(&self, model: &str, prompt: &str) -> Result<String> {
        let res: GenerateResponse = self
            .post("generate", model, &GenerateRequest { model, prompt, stream: false, think: false })
            .await?;
        if res.done_reason.as_deref() != Some("stop") {
            return Err(anyhow::anyhow!("Ollama model {} stopped early: {:?}", model, res.done_reason));
        }
        let response = res.response.trim();
        if response.is_empty() {
            return Err(anyhow::anyhow!("Ollama model {} returned an empty response", model));
        }
        Ok(response.to_owned())
    }

    // send a text to the Ollama /api/embed endpoint and return its embedding
    #[tracing::instrument(skip(self, input), fields(input_len = input.len()))]
    pub async fn embed(&self, model: &str, input: &str) -> Result<Vec<f32>> {
        let res: EmbedResponse = self.post("embed", model, &EmbedRequest { model, input }).await?;
        res.embeddings
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("Ollama model {} returned no embedding", model))
    }

    async fn post<T: DeserializeOwned>(&self, path: &str, model: &str, body: &impl Serialize) -> Result<T> {
        let res = self.client.post(format!("{}/api/{}", self.host, path)).json(body).send().await?;

        if !res.status().is_success() {
            return Err(anyhow::anyhow!("Ollama model {} failed. Server responded with {}", model, res.status()));
        }

        Ok(res.json().await?)
    }
}
