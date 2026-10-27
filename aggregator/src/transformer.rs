use crate::schema::{channels, items, transformations};
use crate::translator;
use anyhow::Result;
use diesel::prelude::*;

pub const TRANSLATION: &str = "translation";

#[derive(Insertable)]
#[diesel(table_name = transformations)]
struct Transformation {
    item_id: i32,
    kind: &'static str,
    title: String,
    content: String,
}

type Item = (i32, String, Option<String>, String);

fn not_translated(conn: &mut SqliteConnection) -> QueryResult<Vec<Item>> {
    let translated = transformations::table
        .filter(transformations::kind.eq(TRANSLATION))
        .select(transformations::item_id);

    items::table
        .inner_join(channels::table)
        .filter(items::published_id.is_null())
        .filter(items::id.ne_all(translated))
        .select((items::id, items::title, items::content, channels::language))
        .load(conn)
}

// translate all unpublished items that have no translation yet
pub fn transform(conn: &mut SqliteConnection) -> Result<()> {
    for (id, title, content, lang) in not_translated(conn)? {
        let Some(content) = content else {
            tracing::warn!("Skip item {}: no content", id);
            continue;
        };

        let (title, content) = if lang == "en" {
            tracing::info!("Skip translation for {}", title);
            (title, content)
        } else {
            (translator::translate(&title)?, translator::translate(&content)?)
        };

        diesel::insert_into(transformations::table)
            .values(Transformation { item_id: id, kind: TRANSLATION, title, content })
            .execute(conn)?;
    }

    Ok(())
}
