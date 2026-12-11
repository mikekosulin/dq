use dq_app::{App, Remote};
use dq_core::DocsetId;
use std::fs;
use std::path::Path;

fn write(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn notes() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "guide/setup.md", "# Setup\n\n## Install\n\nRun make install.\n");
    dir
}

#[tokio::test]
async fn add_indexes_a_folder_for_search_and_read() {
    let src = notes();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let report = app.add(src.path(), Some("notes")).await.unwrap();
    assert_eq!(report.docset.id, DocsetId::new("notes"));
    assert_eq!(report.stats.pages, 1);

    let res = app.search("make install", &[], 5).await.unwrap();
    assert_eq!(res.chunks[0].path, "guide/setup#install");
    let res = app.search("notes Install", &[], 5).await.unwrap();
    assert_eq!(res.symbols[0].path, "guide/setup#install");
    let text = app.read(&DocsetId::new("notes"), "guide/setup#install").unwrap().unwrap();
    assert!(text.contains("Run make install."), "{text}");

    let source = src.path().canonicalize().unwrap().display().to_string();
    assert_eq!(app.docsets().unwrap()[0].source.as_deref(), Some(source.as_str()));
}

#[tokio::test]
async fn add_names_the_docset_after_the_folder() {
    let parent = tempfile::tempdir().unwrap();
    let src = parent.path().join("My Docs");
    write(&src, "a.md", "# A\n\nText.\n");
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    assert_eq!(app.add(&src, None).await.unwrap().docset.id, DocsetId::new("my-docs"));
}

#[tokio::test]
async fn add_rejects_bad_names_and_does_not_replace_devdocs_docsets() {
    let src = notes();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../dq-ingest-devdocs/tests/fixtures/demo");
    app.import_devdocs_dir("demo", &fixture).await.unwrap();
    let err = app.add(src.path(), Some("demo")).await.unwrap_err().to_string();
    assert!(err.contains("--name"), "{err}");
    for bad in ["a/b", "a b", "a:b", ""] {
        assert!(app.add(src.path(), Some(bad)).await.is_err(), "{bad}");
    }
}

#[tokio::test]
async fn update_reads_local_folders_again() {
    let src = notes();
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.add(src.path(), Some("notes")).await.unwrap();
    write(src.path(), "guide/setup.md", "# Setup\n\n## Install\n\nRun cargo install.\n");

    let report = app.update(&Remote::new(&server.url, &server.url)).await.unwrap();
    assert_eq!(report.updated, [DocsetId::new("notes")]);
    let text = app.read(&DocsetId::new("notes"), "guide/setup").unwrap().unwrap();
    assert!(text.contains("cargo install"), "{text}");
}

#[tokio::test]
async fn add_url_follows_the_links_of_llms_txt() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let url = format!("{}/llms/llms.txt", server.url);
    let report = app.add_url(&url, None).await.unwrap();
    assert_eq!(report.docset.name, "Acme");
    assert_eq!(report.docset.id, DocsetId::new("acme"));
    assert_eq!(report.docset.source.as_deref(), Some(url.as_str()));
    assert_eq!(report.stats.pages, 2);
    assert!(!server.paths().iter().any(|p| p.contains("changelog")), "{:?}", server.paths());

    let id = &report.docset.id;
    let res = app.search("connection", std::slice::from_ref(id), 5).await.unwrap();
    assert_eq!(res.chunks[0].path, "api/client#connect");
    let text = app.read(id, "quickstart").unwrap().unwrap();
    assert!(text.contains("acme init"), "{text}");
}

#[tokio::test]
async fn add_url_splits_llms_full_txt_into_pages() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let url = format!("{}/llms/llms-full.txt", server.url);
    let report = app.add_url(&url, Some("acme")).await.unwrap();
    assert_eq!(report.stats.pages, 2);
    let text = app.read(&DocsetId::new("acme"), "client#connect").unwrap().unwrap();
    assert!(text.contains("Opens a connection."), "{text}");
}

#[tokio::test]
async fn add_url_without_pages_is_an_error() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    assert!(app.add_url(&format!("{}/llms/nope.txt", server.url), Some("x")).await.is_err());
}

#[tokio::test]
async fn add_url_falls_back_to_the_host_when_the_title_gives_no_name() {
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    let report = app.add_url(&format!("{}/llms/jp/llms.txt", server.url), None).await.unwrap();
    assert_eq!(report.docset.id, DocsetId::new("127-0-0-1"));
    assert_eq!(app.installed().unwrap(), [DocsetId::new("127-0-0-1")]);
}

#[tokio::test]
async fn update_reports_a_broken_source_and_goes_on() {
    let parent = tempfile::tempdir().unwrap();
    for name in ["aaa", "bbb"] {
        write(&parent.path().join(name), "a.md", "# A\n\nOld text.\n");
    }
    let server = dq_testkit::DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.add(&parent.path().join("aaa"), None).await.unwrap();
    app.add(&parent.path().join("bbb"), None).await.unwrap();
    fs::remove_dir_all(parent.path().join("aaa")).unwrap();
    write(&parent.path().join("bbb"), "a.md", "# A\n\nNew text.\n");

    let report = app.update(&Remote::new(&server.url, &server.url)).await.unwrap();
    assert_eq!(report.updated, [DocsetId::new("bbb")]);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].0, DocsetId::new("aaa"));
    let text = app.read(&DocsetId::new("bbb"), "a").unwrap().unwrap();
    assert!(text.contains("New text."), "{text}");
}

#[tokio::test]
async fn own_docs_with_a_devdocs_name_are_not_replaced_by_devdocs() {
    let src = notes();
    let server = dq_testkit::DevDocsServer::start();
    let remote = Remote::new(&server.url, &server.url);
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.add(src.path(), Some("demo")).await.unwrap();
    let catalog = app.catalog(&remote, false).await.unwrap();
    assert!(app.stale(&catalog).unwrap().is_empty());
    let err = app.install(&remote, "demo").await.unwrap_err().to_string();
    assert!(err.contains("your own docs"), "{err}");
    assert!(app.docsets().unwrap()[0].source.is_some());
}
