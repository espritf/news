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
    Ok(true)
}

fn translate(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_TRANSLATOR_MODEL").unwrap_or_else(|_| "translator".to_owned());
    ollama::generate(&model, text)
}

// replace doc title and content with the stored translation, return false if there is none
pub fn restore(conn: &mut SqliteConnection, doc: &mut Doc) -> QueryResult<bool> {
    let Some((title, content)) = translations::table
        .find(doc.id)
        .select((translations::title, translations::content))
        .first(conn)
        .optional()?
    else {
        return Ok(false);
    };
    doc.title = title;
    doc.content = content;
    Ok(true)
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(translations::table)
        .values((
            translations::item_id.eq(doc.id),
            translations::title.eq(&doc.title),
            translations::content.eq(&doc.content),
        ))
        .execute(conn)
}
