use dq_app::{App, Remote};
use dq_core::DocsetId;
use dq_embed::ModelSpec;
use dq_testkit::{DevDocsServer, FakeEmbedder};
use std::sync::Arc;

async fn app_with_demo() -> (tempfile::TempDir, App) {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap().with_embedder(Arc::new(FakeEmbedder));
    app.import_devdocs_dir("demo", &dq_testkit::demo_dir()).await.unwrap();
    (data, app)
}

fn finds_pop(app_res: &dq_app::SearchResults) -> bool {
    app_res.chunks.iter().any(|h| h.text.contains("Removes the last element"))
}

#[tokio::test]
async fn semantic_search_is_off_by_default() {
    let (_d, app) = app_with_demo().await;
    assert_eq!(app.semantic_model().unwrap(), None);
    assert!(!finds_pop(&app.search("erase final item", &[], 10).await.unwrap()));
}

#[tokio::test]
async fn enabling_builds_vectors_and_search_finds_by_meaning() {
    let (data, app) = app_with_demo().await;
    let report = app.enable_semantic_with(Arc::new(FakeEmbedder)).await.unwrap();
    assert_eq!(report.docsets, 1);
    assert_eq!(report.chunks, 5);
    assert_eq!(app.semantic_model().unwrap().as_deref(), Some("fake"));
    assert!(data.path().join("vectors/demo.bin").exists());
    assert!(finds_pop(&app.search("erase final item", &[], 10).await.unwrap()));
}

#[tokio::test]
async fn new_docsets_get_vectors_while_enabled() {
    let (data, app) = app_with_demo().await;
    app.enable_semantic_with(Arc::new(FakeEmbedder)).await.unwrap();
    app.import_devdocs_dir("other", &dq_testkit::demo_dir()).await.unwrap();
    assert!(data.path().join("vectors/other.bin").exists());
    let res = app.search("erase final item", &[DocsetId::new("other")], 10).await.unwrap();
    assert!(finds_pop(&res) && res.chunks.iter().all(|h| h.docset.as_str() == "other"));
}

#[tokio::test]
async fn disabling_removes_vectors_and_turns_it_off() {
    let (data, app) = app_with_demo().await;
    app.enable_semantic_with(Arc::new(FakeEmbedder)).await.unwrap();
    app.disable_semantic().unwrap();
    assert_eq!(app.semantic_model().unwrap(), None);
    assert!(!data.path().join("vectors").exists());
    assert!(!finds_pop(&app.search("erase final item", &[], 10).await.unwrap()));
}

#[tokio::test]
async fn the_setting_survives_a_restart() {
    let (data, app) = app_with_demo().await;
    app.enable_semantic_with(Arc::new(FakeEmbedder)).await.unwrap();
    drop(app);
    let app = App::open(data.path()).unwrap().with_embedder(Arc::new(FakeEmbedder));
    assert_eq!(app.semantic_model().unwrap().as_deref(), Some("fake"));
    assert!(finds_pop(&app.search("erase final item", &[], 10).await.unwrap()));
}

#[tokio::test]
async fn model_files_download_from_a_mirror() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let remote = Remote::new(&server.url, &server.url).with_models(&format!("{}/models", server.url));
    let spec = ModelSpec::new("org/model", "abc123");
    let dir = app.download_model(&remote, &spec).await.unwrap();
    for f in dq_embed::MODEL_FILES {
        assert!(dir.join(f).exists(), "{f}");
    }
    assert!(
        server.paths().contains(&"/models/org/model/resolve/abc123/model.safetensors".to_string()),
        "{:?}",
        server.paths()
    );
}
