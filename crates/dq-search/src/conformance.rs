use crate::{Query, SearchBackend};
use dq_core::{Chunk, ChunkId, DocsetId};

fn chunk(docset: &str, path: &str, heading: &str, text: &str) -> Chunk {
    Chunk {
        id: ChunkId::for_text(text),
        docset: DocsetId::new(docset),
        path: path.into(),
        headings: vec![heading.into()],
        text: text.into(),
    }
}

pub fn sample_chunks() -> Vec<Chunk> {
    vec![
        chunk("rust", "vec", "push", "Appends an element to the back of a vector."),
        chunk("rust", "vec", "pop", "Removes the last element from a vector and returns it."),
        chunk("rust", "hashmap", "insert", "Inserts a key-value pair into the map."),
        chunk("js", "array", "push", "The push method adds elements to the end of an array."),
    ]
}

pub async fn run_lexical(backend: &dyn SearchBackend) {
    let caps = backend.capabilities();
    assert!(caps.lexical, "{}: lexical capability required for this suite", backend.id());

    let hits = backend.search(&Query::lexical("vector", 10)).await.unwrap();
    assert!(hits.is_empty(), "empty index must return no hits");

    backend.index(&sample_chunks()).await.unwrap();

    let hits = backend.search(&Query::lexical("removes last element", 10)).await.unwrap();
    assert!(!hits.is_empty(), "expected hits");
    assert_eq!(hits[0].headings, ["pop"], "best hit should be `pop`: {hits:?}");
    assert_eq!(hits[0].path, "vec");
    assert_eq!(hits[0].text, "Removes the last element from a vector and returns it.");
    assert_eq!(hits[0].chunk, ChunkId::for_text("Removes the last element from a vector and returns it."));

    let hits = backend.search(&Query::lexical("element", 10)).await.unwrap();
    assert!(hits.len() >= 2);
    assert!(hits.windows(2).all(|w| w[0].score >= w[1].score), "scores must be sorted: {hits:?}");

    let hits = backend.search(&Query::lexical("element", 1)).await.unwrap();
    assert_eq!(hits.len(), 1);

    let q = Query::lexical("push elements", 10).in_docsets([DocsetId::new("js")]);
    let hits = backend.search(&q).await.unwrap();
    assert!(!hits.is_empty());
    assert!(hits.iter().all(|h| h.docset.as_str() == "js"), "docset filter: {hits:?}");

    backend.index(&sample_chunks()).await.unwrap();
    let hits = backend.search(&Query::lexical("inserts key value", 10)).await.unwrap();
    assert_eq!(
        hits.iter().filter(|h| h.headings == ["insert"]).count(),
        1,
        "re-index must not duplicate: {hits:?}"
    );

    let pop = ChunkId::for_text("Removes the last element from a vector and returns it.");
    let insert = ChunkId::for_text("Inserts a key-value pair into the map.");
    let got = backend
        .get(&DocsetId::new("rust"), &[insert.clone(), pop.clone(), ChunkId("missing".into())])
        .await
        .unwrap();
    let ids: Vec<_> = got.iter().map(|h| h.chunk.clone()).collect();
    assert_eq!(ids, [insert, pop], "get keeps the requested order and skips missing ids");
    assert_eq!(got[1].text, "Removes the last element from a vector and returns it.");
    assert!(
        backend
            .get(&DocsetId::new("js"), &[ChunkId::for_text("Inserts a key-value pair into the map.")])
            .await
            .unwrap()
            .is_empty()
    );

    for q in ["Vec::push", "a AND (b", "\"unterminated", "foo:bar", "*", ""] {
        backend.search(&Query::lexical(q, 10)).await.unwrap_or_else(|e| panic!("query {q:?} failed: {e}"));
    }

    let replacement = vec![chunk("hs", "list", "cons", "Prepends an item, replaced text.")];
    backend.index(&[chunk("hs", "list", "head", "Old head text that must go away.")]).await.unwrap();
    backend.replace(&DocsetId::new("hs"), &replacement).await.unwrap();
    let hits = backend.search(&Query::lexical("old head text", 10)).await.unwrap();
    assert!(hits.iter().all(|h| h.headings != ["head"]), "replace must drop old chunks: {hits:?}");
    let hits = backend.search(&Query::lexical("replaced", 10)).await.unwrap();
    assert_eq!(hits.len(), 1, "{hits:?}");
    backend.remove(&DocsetId::new("hs")).await.unwrap();

    backend.remove(&DocsetId::new("rust")).await.unwrap();
    let hits = backend.search(&Query::lexical("vector element map", 10)).await.unwrap();
    assert!(hits.iter().all(|h| h.docset.as_str() != "rust"), "removed docset still present: {hits:?}");
    let hits = backend.search(&Query::lexical("push", 10)).await.unwrap();
    assert_eq!(hits.len(), 1, "other docsets must survive remove: {hits:?}");
}
