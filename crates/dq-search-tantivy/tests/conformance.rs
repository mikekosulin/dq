use dq_search::{Query, SearchBackend, conformance};
use dq_search_tantivy::TantivyBackend;

#[tokio::test]
async fn in_memory_passes_lexical_conformance() {
    let backend = TantivyBackend::in_memory().unwrap();
    conformance::run_lexical(&backend).await;
}

#[tokio::test]
async fn on_disk_passes_lexical_conformance() {
    let dir = tempfile::tempdir().unwrap();
    let backend = TantivyBackend::open(dir.path()).unwrap();
    conformance::run_lexical(&backend).await;
}

#[tokio::test]
async fn on_disk_index_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    {
        let backend = TantivyBackend::open(dir.path()).unwrap();
        backend.index(&conformance::sample_chunks()).await.unwrap();
    }
    let backend = TantivyBackend::open(dir.path()).unwrap();
    let hits = backend.search(&Query::lexical("inserts key value", 10)).await.unwrap();
    assert_eq!(hits[0].headings, ["insert"]);
}

#[tokio::test]
async fn two_instances_can_share_one_index() {
    let dir = tempfile::tempdir().unwrap();
    let reader = TantivyBackend::open(dir.path()).unwrap();
    let writer = TantivyBackend::open(dir.path()).unwrap();
    writer.index(&conformance::sample_chunks()).await.unwrap();
    let other = TantivyBackend::open(dir.path()).unwrap();
    other.remove(&dq_core::DocsetId::new("js")).await.unwrap();
    reader.reload().unwrap();
    let hits = reader.search(&Query::lexical("inserts key value", 10)).await.unwrap();
    assert_eq!(hits[0].headings, ["insert"]);
}
