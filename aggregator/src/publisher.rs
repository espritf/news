use crate::schema::{items, transformations};
use crate::transformer::Kind;
use anyhow::Result;
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::Serialize;
use serde_json;
use serde_json::Value;

#[derive(Serialize)]
pub struct News {
    sources: Vec<String>,
    title: String,
    content: String,
    pub_date: NaiveDateTime,
}

type Item = (i32, String, String, String, NaiveDateTime);

fn not_published(conn: &mut SqliteConnection) -> QueryResult<Vec<Item>> {
    transformations::table
        .inner_join(items::table)
        .filter(transformations::kind.eq(Kind::Translation))
        .filter(items::published_id.is_null())
        .select((items::id, items::link, transformations::title, transformations::content, items::pub_date))
        .load(conn)
}

fn summary(conn: &mut SqliteConnection, item_id: i32) -> QueryResult<Option<String>> {
    transformations::table
        .filter(transformations::item_id.eq(item_id))
        .filter(transformations::kind.eq(Kind::Summarization))
        .select(transformations::content)
        .first(conn)
        .optional()
}

// grab all translated unpublished news and publish them, prefer the summary if there is one
pub fn publish(conn: &mut SqliteConnection) -> Result<()> {

    let items = not_published(conn)?;

    for (id, link, title, content, pub_date) in items {
        let content = summary(conn, id)?.unwrap_or(content);

        let publication = News {
            sources: vec![link],
            title,
            content,
            pub_date,
        };
        
        let endpoint = std::env::var("NEWS_API_ENDPOINT")?;
        let token = std::env::var("NEWS_API_TOKEN")?;
        
        let response = reqwest::blocking::Client::new()
            .post(endpoint)
            .header("auth", token)
            .json(&publication)
            .send()?;
        
        if !response.status().is_success() {
            let status = response.status();
            return Err(anyhow::anyhow!("Failed to publish item. Response with status {}", status));
        }
        
        let json = response.json::<Value>()?;
        
        let published_id = json
            .get("id").ok_or(anyhow::anyhow!("No id in response"))?
            .as_u64().ok_or(anyhow::anyhow!("Id is not a number"))?;
        
        tracing::info!("Item {} published with id: {}", &publication.title, &published_id);

        diesel::update(items::table.filter(items::id.eq(id)))
            .set(items::published_id.eq(published_id as i32)) // Why i32?
            .execute(conn)?;
    }

    Ok(())
}
