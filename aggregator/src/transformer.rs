use crate::schema::{channels, embeddings, items, summaries, translations};
use crate::deduplicator::{self, Verdict};
use crate::{embedder, summarizer, translator};
use anyhow::{Context, Result};
use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime};
use diesel::backend::Backend;
use diesel::deserialize::{self, FromStaticSqlRow};
use diesel::prelude::*;

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Translation,
    Summarization,
    Embedding,
}

// steps for canonical items after deduplication;
// order matters: each step receives the output of the previous one
const PIPELINE: [Kind; 2] = [Kind::Translation, Kind::Summarization];

// an item with title and content; field order matches the select in `restore`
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

// a row with empty title or content is not a valid Doc: loading it fails
impl<ST, DB: Backend> Queryable<ST, DB> for Doc
where
    (i32, String, NaiveDateTime, String, String, String, Option<Vec<u8>>): FromStaticSqlRow<ST, DB>,
{
    type Row = (i32, String, NaiveDateTime, String, String, String, Option<Vec<u8>>);

    fn build((id, link, pub_date, title, content, lang, embedding): Self::Row) -> deserialize::Result<Self> {
        if title.trim().is_empty() {
            return Err(format!("Item {id} has no title ({link})").into());
        }
        if content.trim().is_empty() {
            return Err(format!("Item {id} has no content ({link})").into());
        }
        Ok(Doc { id, link, pub_date, title, content, lang, embedding })
    }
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
    // published canonical items with a pub_date on the given day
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
            (summaries::title, summaries::content).nullable(),
        ))
        .into_boxed();
    let query = match stage {
        Stage::Fetched => query
            .filter(items::published_id.is_null())
            .filter(items::transformed_at.is_null())
            .order((items::pub_date, items::id)),
        Stage::Transformed => query
            .filter(items::published_id.is_null())
            .filter(items::duplicate_of.is_null())
            .filter(items::transformed_at.is_not_null()),
        Stage::Published(date) => {
            let start = date.and_time(NaiveTime::MIN);
            query
                .filter(items::published_id.is_not_null())
                .filter(items::duplicate_of.is_null())
                .filter(items::pub_date.ge(start))
                .filter(items::pub_date.lt(start + Days::new(1)))
                .order(items::pub_date)
        }
    };
    let rows: Vec<(Doc, Option<(String, String, String)>, Option<(String, String)>)> = query.load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(mut doc, translation, summary)| {
            if let Some((title, content, lang)) = translation {
                doc.title = title;
                doc.content = content;
                doc.lang = lang;
            }
            if let Some((title, content)) = summary {
                doc.title = title;
                doc.content = content;
            }
            doc
        })
        .collect())
}

// apply a step to doc and store the result, skip the step if it does not apply
fn run(conn: &mut SqliteConnection, kind: Kind, doc: &mut Doc) -> Result<()> {
    let applied = kind
        .apply(doc)
        .with_context(|| format!("{:?} failed for item {} ({})", kind, doc.id, doc.title))?;
    if !applied {
        tracing::info!("Skip {:?} for {}", kind, doc.title);
        return Ok(());
    }
    tracing::info!("{:?} for {}", kind, doc.title);
    kind.store(conn, doc)?;
    Ok(())
}

// run the pipeline on all unpublished items that are not transformed yet:
// embed the original, mark a duplicate and skip it, translate and summarize the rest
pub fn transform(conn: &mut SqliteConnection) -> Result<()> {
    let threshold = deduplicator::threshold()?;
    let mut canonicals = deduplicator::recent(conn)?;

    for mut doc in restore(conn, Stage::Fetched)? {
        run(conn, Kind::Embedding, &mut doc)?;
        let vector = deduplicator::decode(doc.embedding.as_deref().unwrap_or_default());

        match deduplicator::dedupe(&mut canonicals, doc.id, vector, threshold) {
            Verdict::Duplicate(m) => {
                tracing::info!("Item {} ({}) is a duplicate of {} (similarity {:.3})", doc.id, doc.title, m.item_id, m.similarity);
                diesel::update(items::table.find(doc.id))
                    .set((items::duplicate_of.eq(m.item_id), items::transformed_at.eq(diesel::dsl::now)))
                    .execute(conn)?;
                continue;
            }
            Verdict::Canonical(Some(m)) => tracing::info!(
                "Item {} ({}) is canonical, best match {} (similarity {:.3})",
                doc.id, doc.title, m.item_id, m.similarity
            ),
            Verdict::Canonical(None) => tracing::info!("Item {} ({}) is canonical, no match", doc.id, doc.title),
        }

        for kind in PIPELINE {
            run(conn, kind, &mut doc)?;
        }

        diesel::update(items::table.find(doc.id))
            .set(items::transformed_at.eq(diesel::dsl::now))
            .execute(conn)?;
    }

    Ok(())
}
