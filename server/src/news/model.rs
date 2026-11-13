use crate::schema::news;
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[allow(dead_code)]
type Backend = diesel::sqlite::Sqlite;

#[derive(Serialize, Queryable, Selectable, Debug, PartialEq, Insertable, ToSchema)]
#[diesel(table_name = news)]
#[diesel(check_for_backend(Backend))]
pub struct News {
    id: i32,
    title: String,
    pub_date: NaiveDateTime,
    #[schema(value_type = Vec<String>)]
    sources: serde_json::Value,
    content: String,
}

impl News {
    pub fn new(
        id: i32,
        title: String,
        pub_date: NaiveDateTime,
        sources: Vec<String>,
        content: String,
    ) -> Self {
        Self {
            id,
            title,
            pub_date,
            sources: sources.into(),
            content,
        }
    }
}

#[derive(Deserialize, Debug, ToSchema)]
pub struct NewsInput {
    pub title: String,
    pub_date: NaiveDateTime,
    #[schema(value_type = Vec<String>)]
    sources: serde_json::Value,
    pub content: String,
}

#[derive(Deserialize, Debug, ToSchema)]
pub struct SourceInput {
    pub source: String,
}

#[derive(Debug, PartialEq, Insertable)]
#[diesel(table_name = news)]
#[diesel(check_for_backend(Backend))]
pub struct NewsData {
    title: String,
    pub_date: NaiveDateTime,
    sources: serde_json::Value,
    content: String,
}

#[derive(Debug, PartialEq)]
pub enum NewsError {
    EmptyContent,
}

impl std::fmt::Display for NewsError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::EmptyContent => write!(f, "Content must not be empty"),
        }
    }
}

impl std::error::Error for NewsError {}

impl NewsData {
    pub fn new(input: &NewsInput) -> Result<Self, NewsError> {
        if input.content.trim().is_empty() {
            return Err(NewsError::EmptyContent);
        }

        Ok(Self {
            title: input.title.clone(),
            pub_date: input.pub_date,
            sources: input.sources.clone(),
            content: input.content.clone(),
        })
    }
}

#[derive(Deserialize, Debug, IntoParams)]
pub struct QueryParams {
    /// Maximum number of results to return (defaults to 100).
    pub limit: Option<u8>,
}
