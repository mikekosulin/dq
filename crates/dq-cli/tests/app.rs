use dq_cli::App;
use dq_core::DocsetId;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dq-ingest-devdocs/tests/fixtures/demo")
}

#[tokio::test]
async fn import_reports_stats_and_lists_docset() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let stats = app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    assert_eq!(stats.entries, 4);
    assert_eq!(stats.pages, 2);
    assert_eq!(stats.chunks, 5);
    assert_eq!(app.installed().unwrap(), [DocsetId::new("demo")]);
}

#[tokio::test]
async fn search_returns_symbols_and_chunks_after_reopen() {
    let data = tempfile::tempdir().unwrap();
    App::open(data.path()).unwrap().import_devdocs_dir("demo", &fixture()).await.unwrap();

    let app = App::open(data.path()).unwrap();
    let res = app.search("push", &[], 5).await.unwrap();
    assert_eq!(res.symbols[0].name, "Vec::push");
    assert_eq!(res.chunks[0].headings, ["Vec", "push"]);
}

#[tokio::test]
async fn reimport_is_idempotent() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    let res = app.search("appends element", &[], 10).await.unwrap();
    let push = res.chunks.iter().filter(|h| h.headings == ["Vec", "push"]).count();
    assert_eq!(push, 1, "{:?}", res.chunks);
}

#[tokio::test]
async fn docset_filter_applies_to_symbols_and_chunks() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    let res = app.search("push", &[DocsetId::new("other")], 10).await.unwrap();
    assert!(res.symbols.is_empty());
    assert!(res.chunks.is_empty());
}

#[tokio::test]
async fn import_missing_dir_fails_with_context() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let err = app.import_devdocs_dir("demo", &data.path().join("nope")).await.unwrap_err();
    assert!(format!("{err:#}").contains("index.json"), "{err:#}");
}
