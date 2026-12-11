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
