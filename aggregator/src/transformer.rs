use crate::schema::{channels, items, transformations};
use crate::translator;
use anyhow::Result;
use diesel::prelude::*;
use diesel::expression::AsExpression;
use diesel::serialize::{self, IsNull, Output, ToSql};
use diesel::sql_types::Text;
use diesel::sqlite::Sqlite;

#[derive(Debug, Clone, Copy, AsExpression)]
#[diesel(sql_type = Text)]
pub enum Kind {
    Translation,
}

impl ToSql<Text, Sqlite> for Kind {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Sqlite>) -> serialize::Result {
        out.set_value(match self {
            Kind::Translation => "translation",
        });
        Ok(IsNull::No)
    }
}

#[derive(Insertable)]
#[diesel(table_name = transformations)]
struct Transformation {
    item_id: i32,
    kind: Kind,
    title: String,
    content: String,
}

type Item = (i32, String, Option<String>, String);

fn not_translated(conn: &mut SqliteConnection) -> QueryResult<Vec<Item>> {
    let translated = transformations::table
        .filter(transformations::kind.eq(Kind::Translation))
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
            .values(Transformation { item_id: id, kind: Kind::Translation, title, content })
            .execute(conn)?;
    }

    Ok(())
}
