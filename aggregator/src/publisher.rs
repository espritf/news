use crate::schema::{items, transformations};
use crate::error::IsRequired;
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

type Item = (i32, String, String, Option<String>, NaiveDateTime);

fn not_published(conn: &mut SqliteConnection) -> QueryResult<Vec<Item>> {
    items::table
        .filter(items::transformed_at.is_not_null())
        .filter(items::published_id.is_null())
        .select((items::id, items::link, items::title, items::content, items::pub_date))
        .load(conn)
}

// output of the last applied pipeline step
fn last_transformation(conn: &mut SqliteConnection, item_id: i32) -> QueryResult<Option<(String, String)>> {
    transformations::table
        .filter(transformations::item_id.eq(item_id))
        .order(transformations::id.desc())
        .select((transformations::title, transformations::content))
        .first(conn)
        .optional()
}

// grab all transformed unpublished news and publish the last transformation, or the original if all steps were skipped
pub fn publish(conn: &mut SqliteConnection) -> Result<()> {

    let items = not_published(conn)?;

    for (id, link, title, content, pub_date) in items {
        let (title, content) = match last_transformation(conn, id)? {
            Some(transformed) => transformed,
            None => (title, content.required("item content")?),
        };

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
