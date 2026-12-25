use anyhow::Result;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use utoipa::ToSchema;

#[cfg(test)]
mod bench;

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

// the use of an embedding: a document to store, a query to search with,
// or a text to compare with other texts of the same kind (symmetric)
#[derive(Deserialize, Clone, Copy, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum EmbedKind {
    Document,
    Query,
    Similarity,
}

// the embeddinggemma prompt for the kind, see https://ai.google.dev/gemma/docs/embeddinggemma
fn prompt(kind: EmbedKind, title: Option<&str>, text: &str) -> String {
    match kind {
        EmbedKind::Document => {
            let title = title.filter(|t| !t.is_empty()).unwrap_or("none");
            format!("title: {title} | text: {text}")
        }
        EmbedKind::Query => format!("task: search result | query: {text}"),
        EmbedKind::Similarity => format!("task: sentence similarity | query: {text}"),
    }
}

#[derive(Clone)]
pub struct Ollama {
    client: reqwest::Client,
    host: String,
    translator: String,
    summarizer: String,
    embedder: String,
}

impl Ollama {
    pub fn new(host: String, translator: String, summarizer: String, embedder: String) -> Result<Self> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(1200)).build()?;
        Ok(Self { client, host, translator, summarizer, embedder })
    }

    // translate text to English
    #[tracing::instrument(skip_all, fields(text_len = text.len()))]
    pub async fn translate(&self, text: &str) -> Result<String> {
        self.generate(&self.translator, text).await
    }

    // make a simpler English title and an English summary of an article in any language (title on the first line)
    #[tracing::instrument(skip_all, fields(text_len = text.len()))]
    pub async fn summarize(&self, text: &str) -> Result<String> {
        self.generate(&self.summarizer, text).await
    }

    // embed a text with the embeddinggemma prompt prefix of its kind
    #[tracing::instrument(skip_all, fields(text_len = text.len()))]
    pub async fn embed(&self, kind: EmbedKind, title: Option<&str>, text: &str) -> Result<Vec<f32>> {
        let model = &self.embedder;
        let input = &prompt(kind, title, text);
        let res: EmbedResponse = self.post("embed", model, &EmbedRequest { model, input }).await?;
        res.embeddings
            .into_iter()
            .next()
            .ok_or_else(|| anyhow::anyhow!("Ollama model {} returned no embedding", model))
    }

    // send a prompt to the Ollama /api/generate endpoint and return the reply
    async fn generate(&self, model: &str, prompt: &str) -> Result<String> {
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

    async fn post<T: DeserializeOwned>(&self, path: &str, model: &str, body: &impl Serialize) -> Result<T> {
        let res = self.client.post(format!("{}/api/{}", self.host, path)).json(body).send().await?;

        if !res.status().is_success() {
            return Err(anyhow::anyhow!("Ollama model {} failed. Server responded with {}", model, res.status()));
        }

        Ok(res.json().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_prompt() {
        assert_eq!(prompt(EmbedKind::Document, Some("Rain"), "It rains."), "title: Rain | text: It rains.");
        assert_eq!(prompt(EmbedKind::Document, None, "It rains."), "title: none | text: It rains.");
        assert_eq!(prompt(EmbedKind::Document, Some(""), "It rains."), "title: none | text: It rains.");
    }

    #[test]
    fn query_prompt() {
        assert_eq!(prompt(EmbedKind::Query, Some("Rain"), "rain"), "task: search result | query: rain");
    }

    #[test]
    fn similarity_prompt() {
        assert_eq!(prompt(EmbedKind::Similarity, Some("Rain"), "It rains."), "task: sentence similarity | query: It rains.");
    }
}
