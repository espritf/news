use crate::schema::{channels, items, summaries, translations};
use crate::{summarizer, translator};
use anyhow::Result;
use chrono::NaiveDateTime;
use diesel::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Translation,
    Summarization,
}

// order matters: each step receives the output of the previous one
const PIPELINE: [Kind; 2] = [Kind::Translation, Kind::Summarization];

// field order matches the select in `restore`
#[derive(Queryable)]
pub struct Doc {
    pub id: i32,
    pub link: String,
    pub pub_date: NaiveDateTime,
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

// unpublished items in their current state: the original with the stored step results on top,
// `transformed` selects items that went through the pipeline or items that did not
pub fn restore(conn: &mut SqliteConnection, transformed: bool) -> QueryResult<Vec<Doc>> {
    let rows: Vec<(Doc, Option<(String, String, String)>, Option<String>)> = items::table
        .inner_join(channels::table)
        .left_join(translations::table)
        .left_join(summaries::table)
        .filter(items::published_id.is_null())
        .filter(items::transformed_at.is_not_null().eq(transformed))
        .select((
            (items::id, items::link, items::pub_date, items::title, items::content, channels::language),
            (translations::title, translations::content, translations::lang).nullable(),
            summaries::content.nullable(),
        ))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(mut doc, translation, summary)| {
            if let Some((title, content, lang)) = translation {
                doc.title = title;
                doc.content = content;
                doc.lang = lang;
            }
            if let Some(content) = summary {
                doc.content = content;
            }
            doc
        })
        .collect())
}

// run the pipeline on all unpublished items that are not transformed yet,
// skip steps that do not apply
pub fn transform(conn: &mut SqliteConnection) -> Result<()> {
    for mut doc in restore(conn, false)? {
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
