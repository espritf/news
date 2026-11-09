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
}
