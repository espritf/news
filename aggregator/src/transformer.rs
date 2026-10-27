use crate::schema::{channels, items, transformations};
use crate::{summarizer, translator};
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
    Summarization,
}

impl ToSql<Text, Sqlite> for Kind {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Sqlite>) -> serialize::Result {
        out.set_value(match self {
            Kind::Translation => "translation",
            Kind::Summarization => "summarization",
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

// content longer than this is summarized
const SUMMARIZE_WORDS: usize = 300;

// order matters: each step receives the output of the previous one
const PIPELINE: [Kind; 2] = [Kind::Translation, Kind::Summarization];

struct Doc {
    title: String,
    content: String,
    // language of the source item, steps do not change it
    lang: String,
}

impl Kind {
    fn applies(self, doc: &Doc) -> bool {
        match self {
            Kind::Translation => doc.lang != "en",
            Kind::Summarization => doc.content.split_whitespace().count() > SUMMARIZE_WORDS,
        }
    }

    fn apply(self, doc: Doc) -> Result<Doc> {
        Ok(match self {
            Kind::Translation => Doc {
                title: translator::translate(&doc.title)?,
                content: translator::translate(&doc.content)?,
                ..doc
            },
            Kind::Summarization => Doc {
                content: summarizer::summarize(&doc.content)?,
                ..doc
            },
        })
    }
}

fn stored(conn: &mut SqliteConnection, item_id: i32, kind: Kind) -> QueryResult<Option<(String, String)>> {
    transformations::table
        .filter(transformations::item_id.eq(item_id))
        .filter(transformations::kind.eq(kind))
        .select((transformations::title, transformations::content))
        .first(conn)
        .optional()
}

type Item = (i32, String, Option<String>, String);

fn not_transformed(conn: &mut SqliteConnection) -> QueryResult<Vec<Item>> {
    items::table
        .inner_join(channels::table)
        .filter(items::published_id.is_null())
        .filter(items::transformed_at.is_null())
        .select((items::id, items::title, items::content, channels::language))
        .load(conn)
}

// run the pipeline on all unpublished items that are not transformed yet,
// reuse stored step results and skip steps that do not apply
pub fn transform(conn: &mut SqliteConnection) -> Result<()> {
    for (id, title, content, lang) in not_transformed(conn)? {
        let Some(content) = content else {
            tracing::warn!("Skip item {}: no content", id);
            continue;
        };

        let mut doc = Doc { title, content, lang };
        for kind in PIPELINE {
            if let Some((title, content)) = stored(conn, id, kind)? {
                tracing::info!("Reuse {:?} for {}", kind, title);
                doc = Doc { title, content, ..doc };
                continue;
            }
            if !kind.applies(&doc) {
                tracing::info!("Skip {:?} for {}", kind, doc.title);
                continue;
            }
            tracing::info!("{:?} for {}", kind, doc.title);
            doc = kind.apply(doc)?;
            diesel::insert_into(transformations::table)
                .values(&Transformation { item_id: id, kind, title: doc.title.clone(), content: doc.content.clone() })
                .execute(conn)?;
        }

        diesel::update(items::table.find(id))
            .set(items::transformed_at.eq(diesel::dsl::now))
            .execute(conn)?;
    }

    Ok(())
}
