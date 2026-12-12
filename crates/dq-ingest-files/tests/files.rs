use dq_core::DocsetId;
use dq_ingest_files::{load_dir, markdown_page};
use std::fs;
use std::path::Path;

fn write(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

fn id() -> DocsetId {
    DocsetId::new("notes")
}

#[test]
fn markdown_headings_get_unique_anchors() {
    let md = "# Setup\n\n## Install `dq`\n\nRun make.\n\n```\n## not a heading\n```\n\n## Install `dq`\n\nAgain.\n";
    let page = markdown_page(&id(), "guide/setup", md);
    assert_eq!(page.title, "Setup");
    let names: Vec<_> = page.anchors.iter().map(|(a, _)| a.as_str()).collect();
    assert_eq!(names, ["setup", "install-dq", "install-dq-1"]);
    assert_eq!(page.section("install-dq-1"), Some("## Install `dq`\n\nAgain."));
}

#[test]
fn front_matter_is_removed_and_gives_a_title() {
    let page = markdown_page(&id(), "intro", "---\ntitle: \"Welcome\"\nslug: x\n---\nHello.\n");
    assert_eq!(page.title, "Welcome");
    assert_eq!(page.markdown.trim(), "Hello.");
    assert_eq!(markdown_page(&id(), "guide/intro", "No heading.").title, "intro");
}

#[test]
fn load_dir_reads_markdown_and_html_and_skips_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "index.md", "# Intro\n\nHello.\n");
    write(root, "guide/setup.md", "# Setup\n\n## Install\n\nRun make.\n");
    write(root, "api.html", "<h1>API</h1><h2 id=\"fn-foo\">foo</h2><p>Does foo.</p>");
    write(root, "notes.txt", "not docs");
    write(root, "node_modules/pkg/readme.md", "# Skip");
    write(root, ".git/x.md", "# Skip");

    let docs = load_dir(&id(), root).unwrap();
    let paths: Vec<_> = docs.pages.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["api", "guide/setup", "index"]);
    assert!(docs.pages[0].markdown.contains("Does foo."), "{}", docs.pages[0].markdown);

    let entries: Vec<_> =
        docs.entries.iter().map(|e| (e.name.as_str(), e.kind.as_str(), e.path.as_str())).collect();
    assert!(entries.contains(&("Setup", "Pages", "guide/setup")), "{entries:?}");
    assert!(entries.contains(&("Install", "Sections", "guide/setup#install")), "{entries:?}");
    assert!(entries.contains(&("foo", "Sections", "api#fn-foo")), "{entries:?}");
}

#[test]
fn load_dir_without_docs_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "a.txt", "x");
    let err = load_dir(&id(), dir.path()).unwrap_err().to_string();
    assert!(err.contains("no Markdown or HTML files"), "{err}");
}

#[test]
fn split_full_makes_a_page_per_top_heading() {
    let text = "Intro text.\n\n# Quick start\n\nA.\n\n# Client\n\n## connect\n\nB.\n\n```\n# not a page\n```\n\n# Client\n\nC.\n";
    let pages = dq_ingest_files::split_full(&id(), text);
    let paths: Vec<_> = pages.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["index", "quick-start", "client", "client-1"]);
    assert_eq!(pages[2].title, "Client");
    assert!(pages[2].markdown.contains("# not a page"), "{}", pages[2].markdown);
    assert!(pages[2].anchor("connect").is_some());
}

#[test]
fn llms_links_resolve_against_the_index_and_stay_on_its_host() {
    let text = "# Acme\n\n- [A](/docs/a.md): first\n- [B](b.md)\n- [C](https://acme.dev/c.md#part)\n- [D](https://other.dev/d.md)\n- [A again](/docs/a.md)\n";
    let links = dq_ingest_files::llms_links(text, "https://acme.dev/docs/llms.txt");
    assert_eq!(links, ["https://acme.dev/docs/a.md", "https://acme.dev/docs/b.md", "https://acme.dev/c.md"]);
}

#[test]
fn url_helpers() {
    use dq_ingest_files::{name_from_url, page_path};
    let index = "https://acme.dev/llms.txt";
    assert_eq!(page_path("https://acme.dev/docs/a.md", index), "docs/a");
    assert_eq!(page_path("https://acme.dev/", index), "index");
    assert_eq!(page_path("https://acme.dev/guide/start.html?x=1", index), "guide/start");
    let index = "https://acme.dev/uv/llms.txt";
    assert_eq!(page_path("https://acme.dev/uv/concepts/resolution/index.md", index), "concepts/resolution");
    assert_eq!(page_path("https://acme.dev/uv/index.md", index), "index");
    assert_eq!(page_path("https://acme.dev/other/a.md", index), "other/a");
    assert_eq!(name_from_url("https://docs.acme.dev/llms.txt"), "acme");
    assert_eq!(name_from_url("https://www.react.dev/llms-full.txt"), "react");
    assert_eq!(name_from_url("http://127.0.0.1:8080/llms.txt"), "127-0-0-1");
}

#[test]
fn llms_links_skip_images_and_archives() {
    let text = "# Acme\n\n![logo](/logo.png)\n- [Spec](/spec.pdf)\n- [Zip](/a.zip)\n- [Guide](/guide.md)\n";
    let links = dq_ingest_files::llms_links(text, "https://acme.dev/llms.txt");
    assert_eq!(links, ["https://acme.dev/guide.md"]);
}

#[test]
fn generated_names_never_collide() {
    let pages = dq_ingest_files::split_full(&id(), "# Foo\n\na\n\n# Foo\n\nb\n\n# Foo 1\n\nc\n");
    let mut paths: Vec<_> = pages.iter().map(|p| p.path.clone()).collect();
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), 3, "{paths:?}");
    let page = markdown_page(&id(), "x", "## A\n\na\n\n## A\n\nb\n\n## A 1\n\nc\n");
    let mut anchors: Vec<_> = page.anchors.iter().map(|(a, _)| a.clone()).collect();
    anchors.sort();
    anchors.dedup();
    assert_eq!(anchors.len(), 3, "{anchors:?}");
}

#[test]
fn a_rule_at_the_start_is_not_front_matter_and_a_bom_is_ignored() {
    let page = markdown_page(&id(), "x", "---\n\n# Title\n\nText.\n\n---\n\nMore.\n");
    assert_eq!(page.title, "Title");
    assert!(page.markdown.contains("Text."), "{}", page.markdown);
    assert_eq!(markdown_page(&id(), "x", "\u{feff}# Title\n\nx\n").title, "Title");
}

#[test]
fn markdown_urls_stay_markdown_even_when_the_text_starts_with_a_tag() {
    let body = "<!-- generated -->\n# Bee\n\n## Install\n\nRun bee install.\n";
    let page =
        dq_ingest_files::page_from_url(&id(), "https://bee.dev/docs/a.md", "https://bee.dev/llms.txt", body)
            .unwrap();
    assert_eq!(page.title, "Bee");
    assert!(page.anchor("install").is_some(), "{:?}", page.anchors);
    let html = "<!DOCTYPE html><html><body><h1>Bee</h1><p>Hi.</p></body></html>";
    let page =
        dq_ingest_files::page_from_url(&id(), "https://bee.dev/docs/a", "https://bee.dev/llms.txt", html)
            .unwrap();
    assert!(!page.markdown.contains("<h1>"), "{}", page.markdown);
}

#[test]
fn llms_links_normalize_dot_segments_and_scheme_case() {
    let text = "- [A](./a.md)\n- [A](a.md)\n- [C](../x/c.md)\n- [D](HTTPS://acme.dev/d.md)\n";
    let links = dq_ingest_files::llms_links(text, "https://acme.dev/docs/llms.txt");
    assert_eq!(links, ["https://acme.dev/docs/a.md", "https://acme.dev/x/c.md", "https://acme.dev/d.md"]);
}

#[test]
fn page_paths_use_the_normalized_index_url() {
    use dq_ingest_files::page_path;
    assert_eq!(
        page_path("https://acme.dev/docs/api/client.md", "https://Acme.dev/docs/./llms.txt"),
        "api/client"
    );
}

#[test]
fn bom_in_llms_full_and_comments_in_front_matter() {
    let pages = dq_ingest_files::split_full(&id(), "\u{feff}# Quick start\n\nA.\n");
    assert_eq!(pages[0].path, "quick-start");
    let page = markdown_page(&id(), "x", "---\n# comment\ntitle: Real\n---\nBody.\n");
    assert_eq!(page.title, "Real");
    assert_eq!(page.markdown.trim(), "Body.");
}
