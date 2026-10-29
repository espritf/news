use crate::ollama;
use crate::schema::summaries;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

// content longer than this is summarized
const MIN_WORDS: usize = 300;

pub fn applies(doc: &Doc) -> bool {
    doc.content.split_whitespace().count() > MIN_WORDS
}

pub fn apply(doc: Doc) -> Result<Doc> {
    Ok(Doc {
        content: summarize(&doc.content)?,
        ..doc
    })
}

fn summarize(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_SUMMARIZER_MODEL").unwrap_or_else(|_| "summarizer".to_owned());
    ollama::generate(&model, text)
}

// replace doc content with the stored summary, return false if there is none
pub fn restore(conn: &mut SqliteConnection, item_id: i32, doc: &mut Doc) -> QueryResult<bool> {
    let Some(content) = summaries::table
        .find(item_id)
        .select(summaries::content)
        .first(conn)
        .optional()?
    else {
        return Ok(false);
    };
    doc.content = content;
    Ok(true)
}

pub fn store(conn: &mut SqliteConnection, item_id: i32, content: &str) -> QueryResult<usize> {
    diesel::insert_into(summaries::table)
        .values((summaries::item_id.eq(item_id), summaries::content.eq(content)))
        .execute(conn)
}
