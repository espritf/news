use crate::schema::{embeddings, items};
use anyhow::Result;
use chrono::{Days, Utc};
use diesel::prelude::*;

// compare new items only with items that have a pub_date in this period
const DUPLICATE_WINDOW_DAYS: u64 = 2;
// minimum cosine similarity of two embeddings to treat the items as one story
const DEFAULT_DUPLICATE_THRESHOLD: f32 = 0.85;

// minimum cosine similarity, override with DUPLICATE_THRESHOLD
pub fn threshold() -> Result<f32> {
    match std::env::var("DUPLICATE_THRESHOLD") {
        Ok(v) => Ok(v.parse()?),
        Err(_) => Ok(DEFAULT_DUPLICATE_THRESHOLD),
    }
}

// an item that is not a duplicate, with its embedding
pub struct Canonical {
    pub item_id: i32,
    pub vector: Vec<f32>,
}

// the most similar canonical item
pub struct Match {
    pub item_id: i32,
    pub similarity: f32,
}

pub enum Verdict {
    // the item is a duplicate of the match
    Duplicate(Match),
    // the item is canonical, with its best match below the threshold (if any)
    Canonical(Option<Match>),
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

// transformed canonical items (published or not) with an embedding
// and a pub_date in the last DUPLICATE_WINDOW_DAYS
pub fn recent(conn: &mut SqliteConnection) -> QueryResult<Vec<Canonical>> {
    let since = Utc::now().naive_utc() - Days::new(DUPLICATE_WINDOW_DAYS);
    let rows: Vec<(i32, Vec<u8>)> = items::table
        .inner_join(embeddings::table)
        .filter(items::duplicate_of.is_null())
        .filter(items::transformed_at.is_not_null())
        .filter(items::pub_date.ge(since))
        .select((items::id, embeddings::vector))
        .load(conn)?;
    Ok(rows
        .into_iter()
        .map(|(item_id, vector)| Canonical { item_id, vector: decode(&vector) })
        .collect())
}

// the most similar canonical item
pub fn best(canonicals: &[Canonical], vector: &[f32]) -> Option<Match> {
    canonicals
        .iter()
        .map(|c| Match { item_id: c.item_id, similarity: cosine(&c.vector, vector) })
        .max_by(|a, b| a.similarity.total_cmp(&b.similarity))
}

// compare an item with the canonical items; if it is not a duplicate,
// add it to them so later items can be duplicates of it
pub fn dedupe(canonicals: &mut Vec<Canonical>, item_id: i32, vector: Vec<f32>, threshold: f32) -> Verdict {
    match best(canonicals, &vector) {
        Some(m) if m.similarity >= threshold => Verdict::Duplicate(m),
        best => {
            canonicals.push(Canonical { item_id, vector });
            Verdict::Canonical(best)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn canonical(item_id: i32, vector: Vec<f32>) -> Canonical {
        Canonical { item_id, vector }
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
    fn best_is_the_most_similar() {
        let items = vec![
            canonical(1, vec![1.0, 0.0]),
            canonical(2, vec![0.9, 0.1]),
            canonical(3, vec![0.0, 1.0]),
        ];
        assert_eq!(best(&items, &[0.9, 0.1]).unwrap().item_id, 2);
        assert!(best(&[], &[1.0, 0.0]).is_none());
    }

    #[test]
    fn dedupe_above_threshold_is_duplicate() {
        let mut items = vec![canonical(1, vec![1.0, 0.0]), canonical(2, vec![0.9, 0.1])];
        match dedupe(&mut items, 3, vec![0.9, 0.1], 0.9) {
            Verdict::Duplicate(m) => assert_eq!(m.item_id, 2),
            Verdict::Canonical(_) => panic!("expected a duplicate"),
        }
        // a duplicate is not a candidate for later items
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn dedupe_below_threshold_is_canonical_with_best_match() {
        let mut items = vec![canonical(1, vec![1.0, 0.0])];
        match dedupe(&mut items, 2, vec![0.0, 1.0], 0.9) {
            Verdict::Canonical(Some(m)) => assert_eq!(m.item_id, 1),
            _ => panic!("expected a canonical item with a best match"),
        }
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn dedupe_finds_items_of_the_same_run() {
        let mut items = vec![];
        assert!(matches!(dedupe(&mut items, 1, vec![1.0, 0.0], 0.9), Verdict::Canonical(None)));
        match dedupe(&mut items, 2, vec![1.0, 0.01], 0.9) {
            Verdict::Duplicate(m) => assert_eq!(m.item_id, 1),
            Verdict::Canonical(_) => panic!("expected a duplicate of the first item"),
        }
    }
}
