use crate::schema::{channels, items, translations};
use crate::{summarizer, translator};
use anyhow::Result;
use diesel::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Translation,
    Summarization,
}

// order matters: each step receives the output of the previous one
const PIPELINE: [Kind; 2] = [Kind::Translation, Kind::Summarization];

// field order matches the select in `not_transformed`
#[derive(Queryable)]
pub struct Doc {
    pub id: i32,
    pub title: String,
    pub content: String,
    pub lang: String,
}

impl Kind {
    // transform doc in place, return false if the step does not apply
    fn apply(self, doc: &mut Doc) -> Result<bool> {
        match self {
            Kind::Translation => translator::apply(doc),
            Kind::Summarization => summarizer::apply(doc),
        }
    }

    fn store(self, conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
        match self {
            Kind::Translation => translator::store(conn, doc),
            Kind::Summarization => summarizer::store(conn, doc),
        }
    }
}

// items without content are skipped,
// an item with a stored translation gives a doc with this translation
fn not_transformed(conn: &mut SqliteConnection) -> QueryResult<Vec<Doc>> {
    let rows: Vec<(Doc, Option<(String, String, String)>)> = items::table
        .inner_join(channels::table)
        .left_join(translations::table)
        .filter(items::published_id.is_null())
        .filter(items::transformed_at.is_null())
        .filter(items::content.is_not_null())
        .select((
            (items::id, items::title, items::content.assume_not_null(), channels::language),
            (translations::title, translations::content, translations::lang).nullable(),
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(doc, translation)| match translation {
            Some((title, content, lang)) => Doc { id: doc.id, title, content, lang },
            None => doc,
        })
        .collect())
}

// run the pipeline on all unpublished items that are not transformed yet,
// skip steps that do not apply
pub fn transform(conn: &mut SqliteConnection) -> Result<()> {
    for mut doc in not_transformed(conn)? {
        for kind in PIPELINE {
            if !kind.apply(&mut doc)? {
                tracing::info!("Skip {:?} for {}", kind, doc.title);
                continue;
            }
            tracing::info!("{:?} for {}", kind, doc.title);
            kind.store(conn, &doc)?;
        }

        diesel::update(items::table.find(doc.id))
            .set(items::transformed_at.eq(diesel::dsl::now))
            .execute(conn)?;
    }

    Ok(())
}
