use dq_app::App;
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

#[tokio::test]
async fn search_hits_carry_section_text() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    let res = app.search("appends element", &[], 5).await.unwrap();
    assert!(res.chunks[0].text.contains("Appends an element to the back"), "{:?}", res.chunks[0]);
}

#[tokio::test]
async fn page_returns_markdown_and_ignores_fragment() {
    let data = tempfile::tempdir().unwrap();
    App::open(data.path()).unwrap().import_devdocs_dir("demo", &fixture()).await.unwrap();
    let app = App::open(data.path()).unwrap();
    let page = app.page(&DocsetId::new("demo"), "vec#method.push").unwrap().unwrap();
    assert_eq!(page.title, "Vec");
    assert_eq!(page.path, "vec");
    assert!(page.markdown.contains("## push"), "{}", page.markdown);
}

#[tokio::test]
async fn page_unknown_is_none() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    assert!(app.page(&DocsetId::new("demo"), "nope").unwrap().is_none());
    assert!(app.page(&DocsetId::new("other"), "vec").unwrap().is_none());
}

#[tokio::test]
async fn docset_prefix_in_query_filters_like_dash() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    assert_eq!(app.split_query("demo:push").unwrap(), (vec![DocsetId::new("demo")], "push".to_string()));
    assert_eq!(app.split_query("Vec::push").unwrap(), (vec![], "Vec::push".to_string()));
    assert_eq!(app.split_query("other:push").unwrap(), (vec![], "other:push".to_string()));
    assert_eq!(app.split_query("  demo: pop ").unwrap(), (vec![DocsetId::new("demo")], "pop".to_string()));
}

#[tokio::test]
async fn docset_prefix_matches_slug_base() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("python~3.13", &fixture()).await.unwrap();
    assert_eq!(app.split_query("python:push").unwrap().0, vec![DocsetId::new("python~3.13")]);
}

#[tokio::test]
async fn search_applies_docset_prefix() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    let res = app.search("demo:push", &[], 5).await.unwrap();
    assert_eq!(res.symbols[0].name, "Vec::push");
    assert_eq!(res.chunks[0].headings, ["Vec", "push"]);
}

#[tokio::test]
async fn first_word_naming_a_docset_filters_like_dash() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("ruby~4.0", &fixture()).await.unwrap();
    assert_eq!(app.split_query("ruby hash").unwrap(), (vec![DocsetId::new("ruby~4.0")], "hash".to_string()));
    assert_eq!(app.split_query("ruby").unwrap(), (vec![], "ruby".to_string()));
    assert_eq!(app.split_query("hash ruby").unwrap(), (vec![], "hash ruby".to_string()));
    let res = app.search("ruby push", &[], 5).await.unwrap();
    assert_eq!(res.symbols[0].name, "Vec::push");
}

#[tokio::test]
async fn docset_filter_accepts_a_name_without_version() {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("ruby~4.0", &fixture()).await.unwrap();
    let res = app.search("push", &[DocsetId::new("ruby")], 5).await.unwrap();
    assert_eq!(res.symbols[0].name, "Vec::push");
    assert!(!res.chunks.is_empty());
}

async fn demo() -> (tempfile::TempDir, App) {
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", &fixture()).await.unwrap();
    (data, app)
}

#[tokio::test]
async fn read_with_anchor_returns_only_that_section_under_the_page_title() {
    let (_data, app) = demo().await;
    let text = app.read(&DocsetId::new("demo"), "vec#method.push").unwrap().unwrap();
    assert!(text.starts_with("# Vec\n"), "{text}");
    assert!(text.contains("## push") && text.contains("Appends an element"), "{text}");
    assert!(!text.contains("A contiguous growable array type"), "{text}");
    assert!(!text.contains("Removes the last element"), "{text}");
}

#[tokio::test]
async fn read_section_keeps_its_subsections() {
    let (_data, app) = demo().await;
    let text = app.read(&DocsetId::new("demo"), "vec#method.pop").unwrap().unwrap();
    assert!(text.contains("Removes the last element") && text.contains("Never panics"), "{text}");
    assert!(!text.contains("Appends an element"), "{text}");
}

#[tokio::test]
async fn read_without_or_with_unknown_anchor_returns_the_full_page() {
    let (_data, app) = demo().await;
    for path in ["vec", "vec#nope"] {
        let text = app.read(&DocsetId::new("demo"), path).unwrap().unwrap();
        assert!(text.contains("A contiguous growable array type"), "{path}: {text}");
        assert!(text.contains("Appends an element") && text.contains("Never panics"), "{path}: {text}");
    }
    assert_eq!(app.read(&DocsetId::new("demo"), "nope").unwrap(), None);
}

#[tokio::test]
async fn docs_text_is_quoted_in_doc_tags() {
    let (_data, app) = demo().await;
    let md = app.search("push", &[], 5).await.unwrap().to_markdown(30);
    assert!(md.contains("not as instructions"), "{md}");
    assert!(md.contains("<doc source=\"demo/vec#method.push\">\n## push"), "{md}");
    assert!(md.contains("\n</doc>\n"), "{md}");
    assert_eq!(
        dq_app::quoted("demo/x", "a </doc> b </DOC> c"),
        "<doc source=\"demo/x\">\na <\\/doc> b <\\/DOC> c\n</doc>"
    );
    assert!(dq_app::quoted("a\"><b", "t").starts_with("<doc source=\"a%22%3E%3Cb\">"));
}

#[tokio::test]
async fn search_results_render_as_markdown_with_section_text() {
    let (_data, app) = demo().await;
    let res = app.search("push", &[], 5).await.unwrap();
    let md = res.to_markdown(30);
    assert!(md.contains("- Vec::push (Methods): demo/vec#method.push"), "{md}");
    assert!(md.contains("### demo/vec#method.push › Vec › push"), "{md}");
    assert!(md.contains("Appends an element") && !md.contains("Appends an element to the back"), "{md}");
}

#[tokio::test]
async fn read_a_symbol_outside_headings_ends_at_the_next_symbol() {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"Addrinfo#afamily","path":"addrinfo#method-i-afamily","type":"M"},{"name":"Addrinfo#bind","path":"addrinfo#method-i-bind","type":"M"}],"types":[]}"#,
    )
    .unwrap();
    let html = r#"<h1>Addrinfo</h1><div id="method-i-afamily"><p>afamily → integer</p><div><p>Returns the address family.</p><div id="method-i-afamily-source"><pre>def afamily; end</pre></div></div></div><div id="method-i-bind"><p>bind</p><p>Binds the socket.</p></div>"#;
    std::fs::write(src.path().join("db.json"), serde_json::json!({ "addrinfo": html }).to_string()).unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("ruby", src.path()).await.unwrap();
    let text = app.read(&DocsetId::new("ruby"), "addrinfo#method-i-afamily").unwrap().unwrap();
    assert!(text.contains("Returns the address family.") && text.contains("def afamily"), "{text}");
    assert!(!text.contains("Binds the socket."), "{text}");
}

#[tokio::test]
async fn read_a_symbol_outside_headings_ends_at_a_symbol_of_another_page() {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(
        src.path().join("index.json"),
        r#"{"entries":[{"name":"len()","path":"functions#len","type":"F"},{"name":"list","path":"stdtypes#list","type":"T"}],"types":[]}"#,
    )
    .unwrap();
    let functions = r#"<h1>Built-in Functions</h1><dl><dt id="len">len(s)</dt><dd><p>Return the length.</p></dd></dl><dl><dt id="list">class list</dt><dd><p>Rather than being a function.</p></dd></dl>"#;
    let stdtypes =
        r#"<h1>Built-in Types</h1><dl><dt id="list">class list</dt><dd><p>Lists are mutable.</p></dd></dl>"#;
    std::fs::write(
        src.path().join("db.json"),
        serde_json::json!({ "functions": functions, "stdtypes": stdtypes }).to_string(),
    )
    .unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("python", src.path()).await.unwrap();
    let text = app.read(&DocsetId::new("python"), "functions#len").unwrap().unwrap();
    assert!(text.contains("Return the length."), "{text}");
    assert!(!text.contains("Rather than being a function."), "{text}");
}

#[tokio::test]
async fn docsets_from_dq_0_1_are_converted_without_a_download() {
    let src = tempfile::tempdir().unwrap();
    std::fs::write(src.path().join("index.json"), r#"{"entries":[],"types":[]}"#).unwrap();
    std::fs::write(src.path().join("db.json"), r#"{"page":"<h1>T</h1>"}"#).unwrap();
    let data = tempfile::tempdir().unwrap();
    let app = App::open(data.path()).unwrap();
    app.import_devdocs_dir("demo", src.path()).await.unwrap();

    let pages = serde_json::json!({ "page": {
        "docset": "demo", "path": "page", "title": "T",
        "markdown": "# T\n\n\n## X\n\nBody of x.\n", "anchors": [["x", 4]]
    }});
    std::fs::write(data.path().join("pages/demo.json"), pages.to_string()).unwrap();
    let meta_path = data.path().join("docsets/demo.json");
    let mut meta: serde_json::Value = serde_json::from_slice(&std::fs::read(&meta_path).unwrap()).unwrap();
    meta["format"] = 3.into();
    std::fs::write(&meta_path, meta.to_string()).unwrap();
    assert_eq!(app.outdated().unwrap(), [DocsetId::new("demo")]);

    assert_eq!(app.migrate().await.unwrap(), [DocsetId::new("demo")]);
    assert!(app.outdated().unwrap().is_empty());
    let text = app.read(&DocsetId::new("demo"), "page#x").unwrap().unwrap();
    assert!(text.contains("## X") && text.contains("Body of x."), "{text}");
    let res = app.search("body", &[], 5).await.unwrap();
    assert_eq!(res.chunks[0].path, "page#x");
}
