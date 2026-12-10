use crate::Hit;
use dq_core::{ChunkId, DocsetId};
use std::collections::HashMap;

pub const DEFAULT_K: f32 = 60.0;

pub fn rrf(lists: &[Vec<Hit>], k: f32) -> Vec<Hit> {
    let mut fused: Vec<Hit> = Vec::new();
    let mut slot: HashMap<(&DocsetId, &ChunkId), usize> = HashMap::new();
    for list in lists {
        for (rank, hit) in list.iter().enumerate() {
            let add = 1.0 / (k + rank as f32 + 1.0);
            match slot.get(&(&hit.docset, &hit.chunk)) {
                Some(&i) => fused[i].score += add,
                None => {
                    slot.insert((&hit.docset, &hit.chunk), fused.len());
                    fused.push(Hit { score: add, ..hit.clone() });
                }
            }
        }
    }
    fused.sort_by(|a, b| b.score.total_cmp(&a.score));
    fused
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(id: &str) -> Hit {
        Hit {
            chunk: ChunkId(id.into()),
            docset: DocsetId::new("d"),
            path: format!("p/{id}"),
            headings: vec![],
            text: String::new(),
            score: 0.0,
        }
    }

    fn ids(hits: &[Hit]) -> Vec<&str> {
        hits.iter().map(|h| h.chunk.0.as_str()).collect()
    }

    #[test]
    fn empty_input_gives_empty_output() {
        assert!(rrf(&[], DEFAULT_K).is_empty());
        assert!(rrf(&[vec![], vec![]], DEFAULT_K).is_empty());
    }

    #[test]
    fn single_list_keeps_order_with_rrf_scores() {
        let out = rrf(&[vec![hit("a"), hit("b")]], 1.0);
        assert_eq!(ids(&out), ["a", "b"]);
        assert!((out[0].score - 0.5).abs() < 1e-6);
        assert!((out[1].score - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn items_in_both_lists_rise_to_top() {
        let lexical = vec![hit("a"), hit("b"), hit("c")];
        let vector = vec![hit("c"), hit("d"), hit("b")];
        let out = rrf(&[lexical, vector], DEFAULT_K);
        assert_eq!(ids(&out), ["c", "b", "a", "d"]);
    }

    #[test]
    fn same_chunk_in_different_docsets_is_distinct() {
        let mut other = hit("a");
        other.docset = DocsetId::new("other");
        let out = rrf(&[vec![hit("a"), other]], DEFAULT_K);
        assert_eq!(out.len(), 2);
    }
}
