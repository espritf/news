use crate::app::NewsRepository;
use super::model::{News, NewsData};
use crate::pool::Pool;
use crate::schema::news;
use anyhow::Result;
use axum::async_trait;
use diesel::prelude::*;
use diesel_async::RunQueryDsl;

pub struct NewsRepositoryImpl {
    pool: Pool,
}

impl NewsRepositoryImpl {
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl NewsRepository for NewsRepositoryImpl {
    async fn list(&self, limit: u8) -> Result<Vec<News>> {
        let mut conn = self.pool.get().await?;

        let res = news::table
            .select(News::as_select())
            .order(news::pub_date.desc())
            .limit(limit as i64)
            .load::<News>(&mut conn)
            .await?;

        Ok(res)
    }

    async fn create(&self, input: NewsData) -> Result<News> {
        let mut conn = self.pool.get().await?;

        let news = diesel::insert_into(news::table)
            .values(&input)
            .returning(News::as_returning())
            .get_result::<News>(&mut conn)
            .await?;

        Ok(news)
    }

    // two queries without a transaction: the aggregator is the only writer
    async fn add_source(&self, id: i32, source: String) -> Result<Option<News>> {
        let mut conn = self.pool.get().await?;

        let sources = news::table
            .find(id)
            .select(news::sources)
            .first::<serde_json::Value>(&mut conn)
            .await
            .optional()?;
        let Some(mut sources) = sources else {
            return Ok(None);
        };

        let list = sources
            .as_array_mut()
            .ok_or(anyhow::anyhow!("Sources of news {} is not an array", id))?;
        let source = serde_json::Value::String(source);
        if !list.contains(&source) {
            list.push(source);
        }

        let news = diesel::update(news::table.find(id))
            .set(news::sources.eq(sources))
            .returning(News::as_returning())
            .get_result::<News>(&mut conn)
            .await?;

        Ok(Some(news))
    }
}
