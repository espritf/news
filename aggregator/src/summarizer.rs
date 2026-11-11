use crate::transformer_client;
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
    doc.content = transformer_client::summarize(&doc.content)?;
    Ok(true)
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(summaries::table)
        .values((summaries::item_id.eq(doc.id), summaries::content.eq(&doc.content)))
        .execute(conn)
}
