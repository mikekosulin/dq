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
