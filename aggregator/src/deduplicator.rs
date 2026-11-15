use crate::schema::{embeddings, items};
use chrono::NaiveDateTime;
use diesel::prelude::*;

// a published item with its embedding
pub struct Published {
    pub item_id: i32,
    pub published_id: i32,
    pub vector: Vec<f32>,
}

// f32 values from little-endian bytes, the reverse of the encoding in `embedder::apply`
pub fn decode(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect()
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norms = norm(a) * norm(b);
    if norms == 0.0 {
        return 0.0;
    }
    dot / norms
}

// published items with an embedding and a pub_date from `since`
pub fn recent(conn: &mut SqliteConnection, since: NaiveDateTime) -> QueryResult<Vec<Published>> {
    let rows: Vec<(i32, Option<i32>, Vec<u8>)> = items::table
        .inner_join(embeddings::table)
        .filter(items::published_id.is_not_null())
        .filter(items::pub_date.ge(since))
        .select((items::id, items::published_id, embeddings::vector))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .filter_map(|(item_id, published_id, vector)| {
            Some(Published { item_id, published_id: published_id?, vector: decode(&vector) })
        })
        .collect())
}

// the most similar published item with a similarity of at least `threshold`
pub fn find<'a>(published: &'a [Published], vector: &[f32], threshold: f32) -> Option<(&'a Published, f32)> {
    published
        .iter()
        .map(|p| (p, cosine(&p.vector, vector)))
        .filter(|(_, similarity)| *similarity >= threshold)
        .max_by(|(_, a), (_, b)| a.total_cmp(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn published(item_id: i32, vector: Vec<f32>) -> Published {
        Published { item_id, published_id: item_id * 10, vector }
    }

    #[test]
    fn decode_reverses_encoding() {
        let vector = vec![0.5f32, -1.25, 3.0];
        let bytes: Vec<u8> = vector.iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(decode(&bytes), vector);
    }

    #[test]
    fn cosine_values() {
        assert!((cosine(&[1.0, 0.0], &[2.0, 0.0]) - 1.0).abs() < 1e-6);
        assert!(cosine(&[1.0, 0.0], &[0.0, 1.0]).abs() < 1e-6);
        assert_eq!(cosine(&[0.0, 0.0], &[1.0, 0.0]), 0.0);
    }

    #[test]
    fn find_best_match_above_threshold() {
        let items = vec![
            published(1, vec![1.0, 0.0]),
            published(2, vec![0.9, 0.1]),
            published(3, vec![0.0, 1.0]),
        ];
        // item 1 also passes the threshold, item 2 is the closest
        let (found, _) = find(&items, &[0.9, 0.1], 0.9).unwrap();
        assert_eq!(found.item_id, 2);
    }

    #[test]
    fn find_nothing_below_threshold() {
        let items = vec![published(1, vec![1.0, 0.0])];
        assert!(find(&items, &[0.0, 1.0], 0.9).is_none());
        assert!(find(&[], &[1.0, 0.0], 0.9).is_none());
    }
}
