use crate::transformer_client;
use crate::schema::embeddings;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

// embed doc title and content for deduplication,
// return false if doc already has an embedding (a resumed item)
pub fn apply(doc: &mut Doc) -> Result<bool> {
    if doc.embedding.is_some() {
        return Ok(false);
    }
    let vector = transformer_client::embed(&format!("{}\n\n{}", doc.title, doc.content))?;
    // f32 values as little-endian bytes
    doc.embedding = Some(vector.iter().flat_map(|v| v.to_le_bytes()).collect());
    Ok(true)
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(embeddings::table)
        .values((embeddings::item_id.eq(doc.id), doc.embedding.as_ref().map(|v| embeddings::vector.eq(v))))
        .execute(conn)
}
