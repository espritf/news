use std::sync::Arc;
use crate::news::model::{News, NewsData};
use crate::news::publisher::NewsPublisher;
use anyhow::Result;
use axum::async_trait;
#[cfg(test)]
use mockall::automock;

#[cfg_attr(test, automock)]
#[async_trait]
pub trait NewsRepository: Send + Sync {
    async fn list(&self, limit: u8) -> Result<Vec<News>>;
    async fn create(&self, input: NewsData) -> Result<News>;
    // add the source to the news sources, None if the news does not exist
    async fn add_source(&self, id: i32, source: String) -> Result<Option<News>>;
}

#[derive(Clone)]
pub struct AppState {
    pub repo: Arc<dyn NewsRepository>,
}

impl AppState {
    pub fn publisher(&self) -> NewsPublisher {
        NewsPublisher::new(self.repo.clone())
    }
}
