use crate::ollama;
use crate::schema::translations;
use anyhow::Result;
use diesel::prelude::*;

pub fn translate(text: &str) -> Result<String> {
    let model = std::env::var("OLLAMA_TRANSLATOR_MODEL").unwrap_or_else(|_| "translator".to_owned());
    ollama::generate(&model, text)
}

// stored (title, content) translation of the item
pub fn find(conn: &mut SqliteConnection, item_id: i32) -> QueryResult<Option<(String, String)>> {
    translations::table
        .find(item_id)
        .select((translations::title, translations::content))
        .first(conn)
        .optional()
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
