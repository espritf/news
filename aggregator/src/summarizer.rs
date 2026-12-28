use crate::transformer_client;
use crate::schema::summaries;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

// content longer than this is summarized, override with SUMMARY_MIN_WORDS
const MIN_WORDS: usize = 200;

fn min_words() -> Result<usize> {
    match std::env::var("SUMMARY_MIN_WORDS") {
        Ok(v) => Ok(v.parse()?),
        Err(_) => Ok(MIN_WORDS),
    }
}

// true if the content is long enough to summarize
pub fn applies(doc: &Doc) -> Result<bool> {
    Ok(doc.content.split_whitespace().count() > min_words()?)
}

// summarize doc content in English, return false if content is short;
// the content can be in any language
pub fn apply(doc: &mut Doc) -> Result<bool> {
    if !applies(doc)? {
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
