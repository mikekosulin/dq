use dq_core::{DocsetId, Page};
use dq_ingest_devdocs::{chunk_page, parse_db, parse_docs_list, parse_index};

const DOCS: &str = include_str!("fixtures/docs.json");
const INDEX: &str = include_str!("fixtures/demo/index.json");
const DB: &str = include_str!("fixtures/demo/db.json");

fn demo() -> DocsetId {
    DocsetId::new("demo")
}

#[test]
fn parses_docs_list_with_metadata() {
    let list = parse_docs_list(DOCS).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].slug, "demo");
    assert_eq!(list[1].slug, "react~18");
    assert_eq!(list[1].mtime, 1700000001);
}

#[test]
fn docs_item_maps_empty_version_to_none_and_keeps_attribution() {
    let list = parse_docs_list(DOCS).unwrap();
    let demo = list[0].to_docset();
    assert_eq!(demo.id, DocsetId::new("demo"));
    assert_eq!(demo.version, None);
    assert_eq!(demo.release.as_deref(), Some("1.2.3"));
    assert!(demo.attribution.unwrap().contains("MIT"));

    let react = list[1].to_docset();
    assert_eq!(react.version.as_deref(), Some("18"));
}

#[test]
fn rejects_malformed_json() {
    assert!(parse_docs_list("{not json").is_err());
    assert!(parse_index(&demo(), "[]").is_err());
}

#[test]
fn parses_index_entries() {
    let entries = parse_index(&demo(), INDEX).unwrap();
    assert_eq!(entries.len(), 4);
    let push = entries.iter().find(|e| e.name == "Vec::push").unwrap();
    assert_eq!(push.path, "vec#method.push");
    assert_eq!(push.kind, "Methods");
    assert_eq!(push.docset, demo());
}

#[test]
fn parses_db_into_markdown_pages_sorted_by_path() {
    let pages = parse_db(&demo(), DB).unwrap();
    let paths: Vec<_> = pages.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(paths, ["index", "vec"]);

    let vec = &pages[1];
    assert_eq!(vec.title, "Vec");
    assert!(vec.markdown.contains("# Vec"), "{}", vec.markdown);
    assert!(vec.markdown.contains("## push"), "{}", vec.markdown);
    assert!(!vec.markdown.contains("<p>"), "html must be converted: {}", vec.markdown);
}

#[test]
fn page_title_falls_back_to_path_without_h1() {
    let pages = parse_db(&demo(), r#"{"guide/intro": "<p>No heading</p>"}"#).unwrap();
    assert_eq!(pages[0].title, "guide/intro");
}

#[test]
fn chunks_split_at_headings_with_heading_trail() {
    let pages = parse_db(&demo(), DB).unwrap();
    let chunks = chunk_page(&pages[1]);
    let trails: Vec<Vec<&str>> =
        chunks.iter().map(|c| c.headings.iter().map(String::as_str).collect()).collect();
    assert_eq!(
        trails,
        vec![vec!["Vec"], vec!["Vec", "push"], vec!["Vec", "pop"], vec!["Vec", "pop", "Panics"],]
    );
    let push = &chunks[1];
    assert!(push.text.contains("Appends an element"));
    assert!(push.text.contains("v.push(1);"));
    assert!(!push.text.contains("Removes the last"));
    assert_eq!(push.path, "vec");
    assert_eq!(push.docset, demo());
}

#[test]
fn chunks_have_content_addressed_ids() {
    let pages = parse_db(&demo(), DB).unwrap();
    let a = chunk_page(&pages[1]);
    let b = chunk_page(&pages[1]);
    assert_eq!(a, b);
    let mut ids: Vec<_> = a.iter().map(|c| c.id.clone()).collect();
    ids.dedup();
    assert_eq!(ids.len(), a.len());
}

#[test]
fn page_without_headings_is_a_single_chunk() {
    let page = Page {
        docset: demo(),
        path: "p".into(),
        title: "p".into(),
        markdown: "just text\n\nmore text".into(),
    };
    let chunks = chunk_page(&page);
    assert_eq!(chunks.len(), 1);
    assert!(chunks[0].headings.is_empty());
}

#[test]
fn empty_sections_are_skipped() {
    let page =
        Page { docset: demo(), path: "p".into(), title: "p".into(), markdown: "# A\n\n## B\n\ntext".into() };
    let chunks = chunk_page(&page);
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0].headings, ["A", "B"]);
}

#[test]
fn hashes_inside_code_blocks_are_not_headings() {
    let page = Page {
        docset: demo(),
        path: "p".into(),
        title: "p".into(),
        markdown: "# Shell\n\n```\n# not a heading\nls\n```\n".into(),
    };
    let chunks = chunk_page(&page);
    assert_eq!(chunks.len(), 1);
    assert!(chunks[0].text.contains("# not a heading"));
}
