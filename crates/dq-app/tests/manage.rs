use dq_app::{App, Progress, Remote};
use dq_core::DocsetId;
use dq_testkit::{DevDocsServer, FakeEmbedder};
use std::sync::{Arc, Mutex};

fn remote(server: &DevDocsServer) -> Remote {
    Remote::new(&server.url, &server.url)
}

#[tokio::test]
async fn remove_deletes_one_docset_and_keeps_the_others() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap().with_embedder(Arc::new(FakeEmbedder));
    app.enable_semantic_with(Arc::new(FakeEmbedder)).await.unwrap();
    app.install(&remote(&server), "demo").await.unwrap();
    app.install(&remote(&server), "react").await.unwrap();
    assert!(data.path().join("vectors/demo.bin").exists());

    app.remove(&DocsetId::new("demo")).await.unwrap();
    assert_eq!(app.installed().unwrap(), [DocsetId::new("react")]);
    for dir in ["pages", "symbols", "docsets"] {
        assert!(!data.path().join(dir).join("demo.json").exists(), "{dir}");
    }
    assert!(!data.path().join("vectors/demo.bin").exists());
    let res = app.search("push", &[], 10).await.unwrap();
    assert!(res.symbols.iter().all(|e| e.docset.as_str() == "react"), "{:?}", res.symbols);
    assert!(res.chunks.iter().all(|h| h.docset.as_str() == "react"), "{:?}", res.chunks);
}

#[tokio::test]
async fn stale_lists_docsets_with_a_new_release_or_an_old_format() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.install(&remote(&server), "demo").await.unwrap();
    app.install(&remote(&server), "react").await.unwrap();
    app.import_devdocs_dir("local", &dq_testkit::demo_dir()).await.unwrap();
    let catalog = app.catalog(&remote(&server), false).await.unwrap();
    assert!(app.stale(&catalog).unwrap().is_empty());

    let meta = data.path().join("docsets/react.json");
    let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(&meta).unwrap()).unwrap();
    json["mtime"] = 1.into();
    std::fs::write(&meta, json.to_string()).unwrap();
    assert_eq!(app.stale(&catalog).unwrap(), [DocsetId::new("react")]);
}

#[test]
fn suggestions_come_from_project_files_in_a_folder() {
    let catalog = dq_ingest_devdocs::Catalog::parse(
        &std::fs::read_to_string(dq_testkit::fixtures().join("docs.json")).unwrap(),
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    assert!(dq_app::suggest(dir.path(), &catalog).is_empty());

    std::fs::write(dir.path().join("package.json"), r#"{"dependencies":{"react":"^19"}}"#).unwrap();
    std::fs::write(dir.path().join("pyproject.toml"), "[project]\nname = \"x\"\n").unwrap();
    assert_eq!(dq_app::suggest(dir.path(), &catalog), ["python~3.13", "react"]);
}

fn suggest_for(files: &[(&str, &str)]) -> Vec<String> {
    let catalog = dq_ingest_devdocs::Catalog::parse(
        &std::fs::read_to_string(dq_testkit::fixtures().join("docs.json")).unwrap(),
    )
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    dq_app::suggest(dir.path(), &catalog)
}

#[test]
fn suggestions_pick_the_version_that_the_project_uses() {
    assert_eq!(suggest_for(&[("package.json", r#"{"dependencies": {"react": "^18.2.0"}}"#)]), ["react~18"]);
    assert_eq!(
        suggest_for(&[("package.json", "{\n  \"devDependencies\": {\n    \"react\": \"19.1\"\n  }\n}")]),
        ["react"]
    );
    assert_eq!(
        suggest_for(&[("pyproject.toml", "[project]\nrequires-python = \">=3.12\"\n")]),
        ["python~3.12"]
    );
    assert_eq!(suggest_for(&[(".python-version", "3.12.4\n")]), ["python~3.12"]);
}

#[test]
fn a_pinned_version_wins_over_a_minimum_version() {
    let files =
        [("pyproject.toml", "[project]\nrequires-python = \">=3.12\"\n"), (".python-version", "3.13\n")];
    assert_eq!(suggest_for(&files), ["python~3.13"]);
}

#[test]
fn suggestions_fall_back_to_the_newest_docs_for_unknown_versions() {
    assert_eq!(suggest_for(&[("package.json", r#"{"dependencies": {"react": "^16"}}"#)]), ["react"]);
    assert_eq!(suggest_for(&[("pyproject.toml", "[project]\nrequires-python = \">=3\"\n")]), ["python~3.13"]);
}

#[tokio::test]
async fn progress_sink_can_be_set_on_a_shared_app() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = Arc::new(App::open(data.path()).unwrap());
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    app.set_progress(move |p| sink.lock().unwrap().push(p));
    app.install(&remote(&server), "demo").await.unwrap();
    assert!(log.lock().unwrap().contains(&Progress::Index { chunks: 5 }));
}
