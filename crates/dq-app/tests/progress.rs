use dq_app::{App, Progress, Remote};
use dq_core::DocsetId;
use dq_embed::ModelSpec;
use dq_testkit::{DevDocsServer, FakeEmbedder};
use std::sync::{Arc, Mutex};

fn recording(data: &std::path::Path) -> (App, Arc<Mutex<Vec<Progress>>>) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = log.clone();
    let app = App::open(data).unwrap().with_progress(move |p| sink.lock().unwrap().push(p));
    (app, log)
}

fn kinds(log: &Mutex<Vec<Progress>>) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for p in log.lock().unwrap().iter() {
        let k = match p {
            Progress::Catalog => "catalog",
            Progress::Docset { .. } => "docset",
            Progress::Download { file, .. } if file == "index.json" => "index.json",
            Progress::Download { file, .. } if file == "db.json" => "db.json",
            Progress::Download { .. } => "download",
            Progress::Parse => "parse",
            Progress::Index { .. } => "index",
            Progress::Embed { .. } => "embed",
            Progress::Pages { .. } => "pages",
        };
        if out.last() != Some(&k) {
            out.push(k);
        }
    }
    out
}

fn remote(server: &DevDocsServer) -> Remote {
    Remote::new(&server.url, &server.url)
}

#[tokio::test]
async fn install_reports_each_stage_in_order() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let (app, log) = recording(data.path());
    app.install(&remote(&server), "demo").await.unwrap();

    assert_eq!(kinds(&log), ["catalog", "docset", "index.json", "db.json", "parse", "index"]);
    let log = log.lock().unwrap();
    assert!(log.contains(&Progress::Docset { id: DocsetId::new("demo"), n: 1, total: 1 }), "{log:?}");
    assert!(log.contains(&Progress::Index { chunks: 5 }), "{log:?}");
    let size = std::fs::metadata(dq_testkit::demo_dir().join("db.json")).unwrap().len();
    let last = log.iter().rev().find(|p| matches!(p, Progress::Download { file, .. } if file == "db.json"));
    assert_eq!(
        last,
        Some(&Progress::Download { file: "db.json".into(), done: size, total: Some(size) }),
        "{log:?}"
    );
}

#[tokio::test]
async fn update_counts_only_the_docsets_it_reinstalls() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let (app, log) = recording(data.path());
    app.install(&remote(&server), "demo").await.unwrap();
    app.install(&remote(&server), "react").await.unwrap();
    let old = r#"{"id":"demo","name":"Demo","version":null,"release":"1.2.3","attribution":null}"#;
    std::fs::write(data.path().join("docsets/demo.json"), old).unwrap();
    log.lock().unwrap().clear();

    app.update(&remote(&server)).await.unwrap();
    assert_eq!(kinds(&log)[..3], ["catalog", "docset", "index.json"]);
    let docsets: Vec<_> =
        log.lock().unwrap().iter().filter(|p| matches!(p, Progress::Docset { .. })).cloned().collect();
    assert_eq!(docsets, [Progress::Docset { id: DocsetId::new("demo"), n: 1, total: 1 }]);
}

#[tokio::test]
async fn building_vectors_reports_sections_per_docset() {
    let data = tempfile::tempdir().unwrap();
    let (app, log) = recording(data.path());
    app.import_devdocs_dir("demo", &dq_testkit::demo_dir()).await.unwrap();
    log.lock().unwrap().clear();

    app.enable_semantic_with(Arc::new(FakeEmbedder)).await.unwrap();
    assert_eq!(kinds(&log), ["docset", "embed"]);
    assert_eq!(log.lock().unwrap().last(), Some(&Progress::Embed { done: 5, total: 5 }));
}

#[tokio::test]
async fn model_download_reports_each_file() {
    let server = DevDocsServer::start();
    let data = tempfile::tempdir().unwrap();
    let (app, log) = recording(data.path());
    let remote = remote(&server).with_models(&format!("{}/models", server.url));
    app.download_model(&remote, &ModelSpec::new("org/model", "abc123")).await.unwrap();

    let files: Vec<String> = log
        .lock()
        .unwrap()
        .iter()
        .filter_map(|p| match p {
            Progress::Download { file, .. } => Some(file.clone()),
            _ => None,
        })
        .fold(Vec::new(), |mut v, f| {
            if v.last() != Some(&f) {
                v.push(f);
            }
            v
        });
    assert_eq!(files, dq_embed::MODEL_FILES);
}
