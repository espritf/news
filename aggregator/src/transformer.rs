use crate::schema::{channels, items};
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
    // language of the source item, steps do not change it
    pub lang: String,
}

impl Kind {
    fn applies(self, doc: &Doc) -> bool {
        match self {
            Kind::Translation => translator::applies(doc),
            Kind::Summarization => summarizer::applies(doc),
        }
    }

    fn apply(self, doc: Doc) -> Result<Doc> {
        match self {
            Kind::Translation => translator::apply(doc),
            Kind::Summarization => summarizer::apply(doc),
        }
    }

    // replace doc fields with the stored step result, return false if there is none
    fn restore(self, conn: &mut SqliteConnection, doc: &mut Doc) -> QueryResult<bool> {
        match self {
            Kind::Translation => translator::restore(conn, doc),
            Kind::Summarization => summarizer::restore(conn, doc),
        }
    }

    fn store(self, conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
        match self {
            Kind::Translation => translator::store(conn, doc),
            Kind::Summarization => summarizer::store(conn, doc),
        }
    }
}

// items without content are skipped
fn not_transformed(conn: &mut SqliteConnection) -> QueryResult<Vec<Doc>> {
    items::table
        .inner_join(channels::table)
        .filter(items::published_id.is_null())
        .filter(items::transformed_at.is_null())
        .filter(items::content.is_not_null())
        .select((items::id, items::title, items::content.assume_not_null(), channels::language))
        .load(conn)
}

// run the pipeline on all unpublished items that are not transformed yet,
// reuse stored step results and skip steps that do not apply
pub fn transform(conn: &mut SqliteConnection) -> Result<()> {
    for mut doc in not_transformed(conn)? {
        for kind in PIPELINE {
            if kind.restore(conn, &mut doc)? {
                tracing::info!("Reuse {:?} for {}", kind, doc.title);
                continue;
            }
            if !kind.applies(&doc) {
                tracing::info!("Skip {:?} for {}", kind, doc.title);
                continue;
            }
            tracing::info!("{:?} for {}", kind, doc.title);
            doc = kind.apply(doc)?;
            kind.store(conn, &doc)?;
        }

        diesel::update(items::table.find(doc.id))
            .set(items::transformed_at.eq(diesel::dsl::now))
            .execute(conn)?;
    }

    Ok(())
}
