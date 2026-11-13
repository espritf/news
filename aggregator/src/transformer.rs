use crate::schema::{channels, embeddings, items, summaries, translations};
use crate::{embedder, summarizer, translator};
use anyhow::Result;
use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime};
use diesel::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Translation,
    Summarization,
    Embedding,
}

// order matters: each step receives the output of the previous one
const PIPELINE: [Kind; 3] = [Kind::Translation, Kind::Summarization, Kind::Embedding];

// field order matches the select in `restore`
#[derive(Queryable)]
pub struct Doc {
    pub id: i32,
    pub link: String,
    pub pub_date: NaiveDateTime,
    pub title: String,
    pub content: String,
    pub lang: String,
    // f32 values as little-endian bytes
    pub embedding: Option<Vec<u8>>,
}

impl Kind {
    // transform doc in place, return false if the step does not apply
    fn apply(self, doc: &mut Doc) -> Result<bool> {
        match self {
            Kind::Translation => translator::apply(doc),
            Kind::Summarization => summarizer::apply(doc),
            Kind::Embedding => embedder::apply(doc),
        }
    }

    fn store(self, conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
        match self {
            Kind::Translation => translator::store(conn, doc),
            Kind::Summarization => summarizer::store(conn, doc),
            Kind::Embedding => embedder::store(conn, doc),
        }
    }
}

// which items `restore` loads
pub enum Stage {
    // unpublished items that did not go through the pipeline
    Fetched,
    // unpublished items that went through the pipeline and are not duplicates
    Transformed,
    // published items with a pub_date on the given day
    Published(NaiveDate),
}

// items of a stage in their current state: the original with the stored step results on top
pub fn restore(conn: &mut SqliteConnection, stage: Stage) -> QueryResult<Vec<Doc>> {
    let query = items::table
        .inner_join(channels::table)
        .left_join(translations::table)
        .left_join(summaries::table)
        .left_join(embeddings::table)
        .select((
            (
                items::id,
                items::link,
                items::pub_date,
                items::title,
                items::content,
                channels::language,
                embeddings::vector.nullable(),
            ),
            (translations::title, translations::content, translations::lang).nullable(),
            summaries::content.nullable(),
        ))
        .into_boxed();
    let query = match stage {
        Stage::Fetched => query
            .filter(items::published_id.is_null())
            .filter(items::transformed_at.is_null()),
        Stage::Transformed => query
            .filter(items::published_id.is_null())
            .filter(items::duplicate_of.is_null())
            .filter(items::transformed_at.is_not_null()),
        Stage::Published(date) => {
            let start = date.and_time(NaiveTime::MIN);
            query
                .filter(items::published_id.is_not_null())
                .filter(items::pub_date.ge(start))
                .filter(items::pub_date.lt(start + Days::new(1)))
                .order(items::pub_date)
        }
    };
    let rows: Vec<(Doc, Option<(String, String, String)>, Option<String>)> = query.load(conn)?;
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
    for mut doc in restore(conn, Stage::Fetched)? {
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
