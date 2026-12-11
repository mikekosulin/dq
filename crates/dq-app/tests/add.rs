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
