use crate::ollama;
use crate::schema::summaries;
use anyhow::Result;
use diesel::prelude::*;

pub fn summarize(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_SUMMARIZER_MODEL").unwrap_or_else(|_| "summarizer".to_owned());
    ollama::generate(&model, text)
}

// stored summary of the item
pub fn find(conn: &mut SqliteConnection, item_id: i32) -> QueryResult<Option<String>> {
    summaries::table
        .find(item_id)
        .select(summaries::content)
        .first(conn)
        .optional()
}

pub fn store(conn: &mut SqliteConnection, item_id: i32, content: &str) -> QueryResult<usize> {
    diesel::insert_into(summaries::table)
        .values((summaries::item_id.eq(item_id), summaries::content.eq(content)))
        .execute(conn)
}
