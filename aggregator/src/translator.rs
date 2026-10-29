use crate::ollama;
use crate::schema::translations;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

pub fn applies(doc: &Doc) -> bool {
    doc.lang != "en"
}

pub fn apply(doc: Doc) -> Result<Doc> {
    Ok(Doc {
        title: translate(&doc.title)?,
        content: translate(&doc.content)?,
        ..doc
    })
}

fn translate(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_TRANSLATOR_MODEL").unwrap_or_else(|_| "translator".to_owned());
    ollama::generate(&model, text)
}

// replace doc title and content with the stored translation, return false if there is none
pub fn restore(conn: &mut SqliteConnection, item_id: i32, doc: &mut Doc) -> QueryResult<bool> {
    let Some((title, content)) = translations::table
        .find(item_id)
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

pub fn store(conn: &mut SqliteConnection, item_id: i32, title: &str, content: &str) -> QueryResult<usize> {
    diesel::insert_into(translations::table)
        .values((
            translations::item_id.eq(item_id),
            translations::title.eq(title),
            translations::content.eq(content),
        ))
        .execute(conn)
}
