use crate::schema::{items, summaries, translations};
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

type Item = (i32, String, String, Option<String>, NaiveDateTime, Option<String>, Option<String>, Option<String>);

// items with their stored step results
fn not_published(conn: &mut SqliteConnection) -> QueryResult<Vec<Item>> {
    items::table
        .left_join(translations::table)
        .left_join(summaries::table)
        .filter(items::transformed_at.is_not_null())
        .filter(items::published_id.is_null())
        .select((
            items::id,
            items::link,
            items::title,
            items::content,
            items::pub_date,
            translations::title.nullable(),
            translations::content.nullable(),
            summaries::content.nullable(),
        ))
        .load(conn)
}

// grab all transformed unpublished news and publish the output of the last applied step, or the original if all steps were skipped
pub fn publish(conn: &mut SqliteConnection) -> Result<()> {

    let items = not_published(conn)?;

    for (id, link, title, content, pub_date, translated_title, translated_content, summary) in items {
        let title = translated_title.unwrap_or(title);
        let content = summary.or(translated_content).or(content).required("item content")?;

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
