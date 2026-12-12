use dq_app::{App, Remote};
use dq_core::DocsetId;
use dq_testkit::DevDocsServer;

fn remote(server: &DevDocsServer) -> Remote {
    Remote::new(&server.url, &server.url)
}

#[tokio::test]
async fn install_resolves_alias_downloads_and_imports() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();

    let report = app.install(&remote(&server), "py").await.unwrap();
    assert_eq!(report.docset.id, DocsetId::new("python~3.13"));
    assert_eq!(report.docset.release.as_deref(), Some("3.13.8"));
    assert_eq!(report.stats.chunks, 5);
    assert_eq!(app.installed().unwrap(), [DocsetId::new("python~3.13")]);

    let paths = server.paths();
    assert!(paths.contains(&"/python~3.13/index.json?1700000003".to_string()), "{paths:?}");
    assert!(paths.contains(&"/python~3.13/db.json?1700000003".to_string()), "{paths:?}");
    let ua = server.requests.lock().unwrap()[0].user_agent.clone();
    assert!(ua.starts_with("dq/"), "{ua}");

    let res = app.search("push", &[DocsetId::new("python~3.13")], 5).await.unwrap();
    assert_eq!(res.symbols[0].name, "Vec::push");
}

#[tokio::test]
async fn installed_docsets_keep_metadata_and_attribution() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.install(&remote(&server), "demo").await.unwrap();
    let list = app.docsets().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "Demo");
    assert!(list[0].attribution.as_deref().unwrap().contains("MIT"));
}

#[tokio::test]
async fn install_unknown_suggests_names() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let err = format!("{:#}", app.install(&remote(&server), "pyth").await.unwrap_err());
    assert!(err.contains("python~3.13"), "{err}");
}

#[tokio::test]
async fn catalog_is_cached_for_offline_use() {
    let data = tempfile::tempdir().unwrap();
    {
        let server = DevDocsServer::start();
        let app = App::open(data.path()).unwrap();
        assert_eq!(app.catalog(&remote(&server), false).await.unwrap().items.len(), 5);
    }
    let app = App::open(data.path()).unwrap();
    let offline = Remote::new("http://127.0.0.1:9", "http://127.0.0.1:9");
    let catalog = app.catalog(&offline, false).await.unwrap();
    assert_eq!(catalog.search("react", 5).len(), 2);
}

#[tokio::test]
async fn catalog_refresh_fetches_again() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.catalog(&remote(&server), false).await.unwrap();
    app.catalog(&remote(&server), false).await.unwrap();
    app.catalog(&remote(&server), true).await.unwrap();
    let fetched = server.paths().iter().filter(|p| p.starts_with("/docs.json")).count();
    assert_eq!(fetched, 2);
}

#[tokio::test]
async fn docsets_from_an_older_format_are_outdated_and_update_reinstalls_them() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.install(&remote(&server), "demo").await.unwrap();
    assert!(app.outdated().unwrap().is_empty());

    let meta = data.path().join("docsets/demo.json");
    let old = serde_json::json!({ "id": "demo", "name": "Demo", "version": null, "release": "1.2.3", "attribution": null });
    std::fs::write(&meta, old.to_string()).unwrap();
    assert_eq!(app.outdated().unwrap(), [DocsetId::new("demo")]);
    assert!(app.migrate().await.unwrap().is_empty());
    assert_eq!(app.outdated().unwrap(), [DocsetId::new("demo")]);

    let report = app.update(&remote(&server)).await.unwrap();
    assert_eq!(report.updated, [DocsetId::new("demo")]);
    assert!(app.outdated().unwrap().is_empty());
}

#[tokio::test]
async fn update_skips_current_docsets_and_local_imports() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.install(&remote(&server), "demo").await.unwrap();
    app.import_devdocs_dir("local", &dq_testkit::demo_dir()).await.unwrap();
    let before = server.paths().len();

    let report = app.update(&remote(&server)).await.unwrap();
    assert!(report.updated.is_empty(), "{report:?}");
    assert_eq!(report.current, [DocsetId::new("demo")]);
    assert_eq!(report.skipped, [DocsetId::new("local")]);
    let downloads = server.paths()[before..].iter().filter(|p| p.contains("/db.json")).count();
    assert_eq!(downloads, 0);
}

#[tokio::test]
async fn search_results_name_the_docset_versions_they_come_from() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.install(&remote(&server), "py").await.unwrap();
    app.install(&remote(&server), "demo").await.unwrap();

    let res = app.search("push", &[DocsetId::new("python~3.13")], 5).await.unwrap();
    let titles: Vec<_> = res.sources.iter().map(|d| d.title()).collect();
    assert_eq!(titles, ["Python 3.13.8"]);
    let md = res.to_markdown(100);
    assert!(md.starts_with("Docs: Python 3.13.8 (python~3.13)\n\n## "), "{md}");
    assert!(!md.contains("\n\n\n"), "{md}");
}
