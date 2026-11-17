use crate::schema::items;
use crate::transformer;
use anyhow::Result;
use chrono::NaiveDateTime;
use diesel::prelude::*;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize)]
pub struct News {
    sources: Vec<String>,
    title: String,
    content: String,
    pub_date: NaiveDateTime,
}

// publish all transformed unpublished canonical items in their current state,
// then add the link of each duplicate to the sources of its published original
pub fn publish(conn: &mut SqliteConnection) -> Result<()> {
    let endpoint = std::env::var("NEWS_API_ENDPOINT")?;
    let token = std::env::var("NEWS_API_TOKEN")?;
    let client = reqwest::blocking::Client::new();

    for doc in transformer::restore(conn, transformer::Stage::Transformed)? {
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
    }

    for (id, link, published_id) in unsent_duplicates(conn)? {
        post(&client, &format!("{}/{}/sources", endpoint, published_id), &token, &json!({ "source": link }))?;

        tracing::info!("Item {} added as a source of news {}", id, published_id);

        // a sent duplicate has the published_id of its original
        diesel::update(items::table.find(id))
            .set(items::published_id.eq(published_id))
            .execute(conn)?;
    }

    Ok(())
}

// unsent duplicates whose original is published: (item id, link, published_id of the original)
fn unsent_duplicates(conn: &mut SqliteConnection) -> QueryResult<Vec<(i32, String, i32)>> {
    let originals = diesel::alias!(items as originals);
    let rows: Vec<(i32, String, Option<i32>)> = items::table
        .inner_join(originals.on(items::duplicate_of.eq(originals.field(items::id).nullable())))
        .filter(items::published_id.is_null())
        .filter(originals.field(items::published_id).is_not_null())
        .select((items::id, items::link, originals.field(items::published_id)))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, link, published_id)| Some((id, link, published_id?)))
        .collect())
}

fn post(client: &reqwest::blocking::Client, url: &str, token: &str, body: &impl Serialize) -> Result<Value> {
    let response = client.post(url).header("auth", token).json(body).send()?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!("POST {} failed with status {}", url, response.status()));
    }

    Ok(response.json()?)
}
