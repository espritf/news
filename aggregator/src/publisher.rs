use crate::deduplicator::{self, Published};
use crate::schema::items;
use crate::transformer;
use anyhow::Result;
use chrono::{Days, NaiveDateTime, Utc};
use diesel::prelude::*;
use serde::Serialize;
use serde_json::{json, Value};

// compare new items only with items published in this period
const DUPLICATE_WINDOW_DAYS: u64 = 2;
// minimum cosine similarity of two embeddings to treat the items as one story
const DEFAULT_DUPLICATE_THRESHOLD: f32 = 0.85;

#[derive(Serialize)]
pub struct News {
    sources: Vec<String>,
    title: String,
    content: String,
    pub_date: NaiveDateTime,
}

// grab all transformed unpublished news and publish their current state,
// add a duplicate to the sources of the published news instead of publishing it
pub fn publish(conn: &mut SqliteConnection) -> Result<()> {
    let endpoint = std::env::var("NEWS_API_ENDPOINT")?;
    let token = std::env::var("NEWS_API_TOKEN")?;
    let threshold = match std::env::var("DUPLICATE_THRESHOLD") {
        Ok(v) => v.parse()?,
        Err(_) => DEFAULT_DUPLICATE_THRESHOLD,
    };
    let client = reqwest::blocking::Client::new();

    let since = Utc::now().naive_utc() - Days::new(DUPLICATE_WINDOW_DAYS);
    let mut published = deduplicator::recent(conn, since)?;

    for doc in transformer::restore(conn, transformer::Stage::Transformed)? {
        let vector = doc.embedding.as_deref().map(deduplicator::decode);

        if let Some((original, similarity)) =
            vector.as_ref().and_then(|v| deduplicator::find(&published, v, threshold))
        {
            post(&client, &format!("{}/{}/sources", endpoint, original.published_id), &token, &json!({ "source": doc.link }))?;

            tracing::info!(
                "Item {} is a duplicate of {} (similarity {:.3})",
                doc.title, original.published_id, similarity
            );

            diesel::update(items::table.find(doc.id))
                .set(items::duplicate_of.eq(original.item_id))
                .execute(conn)?;
            continue;
        }

        let publication = News {
            sources: vec![doc.link],
            title: doc.title,
            content: doc.content,
            pub_date: doc.pub_date,
        };

        let json = post(&client, &endpoint, &token, &publication)?;

        let published_id = json
            .get("id").ok_or(anyhow::anyhow!("No id in response"))?
            .as_u64().ok_or(anyhow::anyhow!("Id is not a number"))? as i32;

        tracing::info!("Item {} published with id: {}", &publication.title, &published_id);

        diesel::update(items::table.find(doc.id))
            .set(items::published_id.eq(published_id))
            .execute(conn)?;

        // so later items of this run can be duplicates of this one
        if let Some(vector) = vector {
            published.push(Published { item_id: doc.id, published_id, vector });
        }
    }

    Ok(())
}

fn post(client: &reqwest::blocking::Client, url: &str, token: &str, body: &impl Serialize) -> Result<Value> {
    let response = client.post(url).header("auth", token).json(body).send()?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!("POST {} failed with status {}", url, response.status()));
    }

    Ok(response.json()?)
}
