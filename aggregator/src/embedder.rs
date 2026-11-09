use crate::ollama;
use crate::schema::embeddings;
use crate::transformer::Doc;
use anyhow::Result;
use diesel::prelude::*;

// embed doc title and content (the summary if the doc is summarized)
pub fn apply(doc: &mut Doc) -> Result<bool> {
    let model = std::env::var("OLLAMA_EMBEDDER_MODEL").unwrap_or_else(|_| "embeddinggemma".to_owned());
    let vector = ollama::embed(&model, &format!("{}\n\n{}", doc.title, doc.content))?;
    // f32 values as little-endian bytes
    doc.embedding = Some(vector.iter().flat_map(|v| v.to_le_bytes()).collect());
    Ok(true)
}

pub fn store(conn: &mut SqliteConnection, doc: &Doc) -> QueryResult<usize> {
    diesel::insert_into(embeddings::table)
        .values((embeddings::item_id.eq(doc.id), doc.embedding.as_ref().map(|v| embeddings::vector.eq(v))))
        .execute(conn)
}
