use crate::schema::items;
use crate::transformer;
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

// grab all transformed unpublished news and publish their current state
pub fn publish(conn: &mut SqliteConnection) -> Result<()> {

    for doc in transformer::restore(conn, transformer::Stage::Transformed)? {
        let id = doc.id;
        let publication = News {
            sources: vec![doc.link],
            title: doc.title,
            content: doc.content,
            pub_date: doc.pub_date,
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
