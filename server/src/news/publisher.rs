use crate::app::NewsRepository;
use crate::news::model::{News, NewsData, NewsInput};
use anyhow::Result;
use std::sync::Arc;

#[derive(Clone)]
pub struct NewsPublisher {
    repo: Arc<dyn NewsRepository>,
}

impl NewsPublisher {
    pub fn new(repo: Arc<dyn NewsRepository>) -> Self {
        Self { repo }
    }

    pub async fn publish(&self, input: NewsInput) -> Result<News> {
        self.repo.create(NewsData::new(&input)?).await
    }
}
