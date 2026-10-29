use crate::ollama;
use crate::schema::translations;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

// translate doc title and content, return false if doc is in English
pub fn apply(doc: &mut Doc) -> Result<bool> {
    if doc.lang == "en" {
        return Ok(false);
    }
    let title = translate(&doc.title)?;
    doc.content = translate(&doc.content)?;
    doc.title = title;
    doc.lang = "en".to_owned();
    Ok(true)
}

fn translate(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_TRANSLATOR_MODEL").unwrap_or_else(|_| "translator".to_owned());
    ollama::generate(&model, text)
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(translations::table)
        .values((
            translations::item_id.eq(doc.id),
            translations::title.eq(&doc.title),
            translations::content.eq(&doc.content),
            translations::lang.eq(&doc.lang),
        ))
        .execute(conn)
}
