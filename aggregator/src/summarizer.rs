use crate::ollama;
use crate::schema::summaries;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

// content longer than this is summarized
const MIN_WORDS: usize = 300;

// summarize doc content, return false if content is short
pub fn apply(doc: &mut Doc) -> Result<bool> {
    if doc.content.split_whitespace().count() <= MIN_WORDS {
        return Ok(false);
    }
    doc.content = summarize(&doc.content)?;
    Ok(true)
}

fn summarize(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_SUMMARIZER_MODEL").unwrap_or_else(|_| "summarizer".to_owned());
    ollama::generate(&model, text)
}

// replace doc content with the stored summary, return false if there is none
pub fn restore(conn: &mut SqliteConnection, doc: &mut Doc) -> QueryResult<bool> {
    let Some(content) = summaries::table
        .find(doc.id)
        .select(summaries::content)
        .first(conn)
        .optional()?
    else {
        return Ok(false);
    };
    doc.content = content;
    Ok(true)
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(summaries::table)
        .values((summaries::item_id.eq(doc.id), summaries::content.eq(&doc.content)))
        .execute(conn)
}
