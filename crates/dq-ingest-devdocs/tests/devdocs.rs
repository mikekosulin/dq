use dq_core::{DocsetId, Page};
use dq_ingest_devdocs::{Catalog, chunk_page, parse_db, parse_docs_list, parse_index};

const DOCS: &str = include_str!("fixtures/docs.json");
const INDEX: &str = include_str!("fixtures/demo/index.json");
const DB: &str = include_str!("fixtures/demo/db.json");

fn demo() -> DocsetId {
    DocsetId::new("demo")
}

#[test]
fn parses_docs_list_with_metadata() {
    let list = parse_docs_list(DOCS).unwrap();
    assert_eq!(list.len(), 5);
    assert_eq!(list[0].slug, "demo");
    assert_eq!(list[4].slug, "react~18");
    assert_eq!(list[4].mtime, 1700000001);
    assert_eq!(list[1].alias.as_deref(), Some("py"));
    assert_eq!(list[1].db_size, 300);
}

#[test]
fn docs_item_maps_empty_version_to_none_and_keeps_attribution() {
    let list = parse_docs_list(DOCS).unwrap();
    let demo = list[0].to_docset();
    assert_eq!(demo.id, DocsetId::new("demo"));
    assert_eq!(demo.version, None);
    assert_eq!(demo.release.as_deref(), Some("1.2.3"));
    assert!(demo.attribution.unwrap().contains("MIT"));

    let react = list[4].to_docset();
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
    assert_eq!(push.path, "vec#method.push");
    assert_eq!(push.docset, demo());
}

#[test]
fn chunk_path_points_to_the_nearest_heading_with_an_anchor() {
    let pages = parse_db(&demo(), DB).unwrap();
    let paths: Vec<_> = chunk_page(&pages[1]).into_iter().map(|c| c.path).collect();
    assert_eq!(paths, ["vec", "vec#method.push", "vec#method.pop", "vec#method.pop"]);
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
        anchors: vec![],
    };
    let chunks = chunk_page(&page);
    assert_eq!(chunks.len(), 1);
    assert!(chunks[0].headings.is_empty());
}

#[test]
fn empty_sections_are_skipped() {
    let page = Page {
        docset: demo(),
        path: "p".into(),
        title: "p".into(),
        markdown: "# A\n\n## B\n\ntext".into(),
        anchors: vec![],
    };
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
        anchors: vec![],
    };
    let chunks = chunk_page(&page);
    assert_eq!(chunks.len(), 1);
    assert!(chunks[0].text.contains("# not a heading"));
}

fn catalog() -> Catalog {
    Catalog::parse(DOCS).unwrap()
}

#[test]
fn catalog_resolves_exact_slug() {
    assert_eq!(catalog().resolve("python~3.12").unwrap().slug, "python~3.12");
    assert_eq!(catalog().resolve("react~18").unwrap().slug, "react~18");
}

#[test]
fn catalog_resolves_name_base_slug_and_alias_to_newest() {
    for q in ["python", "Python", "py", " PY "] {
        assert_eq!(catalog().resolve(q).unwrap().slug, "python~3.13", "{q}");
    }
    assert_eq!(catalog().resolve("react").unwrap().slug, "react");
}

#[test]
fn catalog_unknown_name_suggests_close_matches() {
    let err = catalog().resolve("pyth").unwrap_err();
    assert!(err.suggestions.iter().any(|s| s == "python~3.13"), "{err:?}");
    assert!(catalog().resolve("zzz").unwrap_err().suggestions.is_empty());
}

#[test]
fn catalog_search_ranks_matches() {
    let c = catalog();
    let slugs: Vec<_> = c.search("py", 10).iter().map(|i| i.slug.as_str()).collect();
    assert_eq!(slugs, ["python~3.13", "python~3.12"]);
    assert_eq!(c.search("", 10).len(), 5);
    assert_eq!(c.search("re", 1).len(), 1);
}

#[test]
fn devdocs_pre_blocks_become_fenced_code_with_language_and_indentation() {
    let html = r#"{"p": "<h1>A</h1><pre class=\"ruby\" data-language=\"ruby\"># File a.rb, line 1\ndef a\n  b &lt;&lt; 1\nend</pre><p>after</p>"}"#;
    let page = &parse_db(&demo(), html).unwrap()[0];
    assert!(
        page.markdown.contains("```ruby\n# File a.rb, line 1\ndef a\n  b << 1\nend\n```"),
        "{}",
        page.markdown
    );
    let chunks = chunk_page(page);
    assert_eq!(chunks.len(), 1, "{chunks:?}");
    assert_eq!(chunks[0].headings, ["A"]);
}

#[test]
fn pre_without_language_is_still_fenced() {
    let page = &parse_db(&demo(), r#"{"p": "<pre>x\n  y</pre>"}"#).unwrap()[0];
    assert!(page.markdown.contains("```\nx\n  y\n```"), "{}", page.markdown);
}

#[test]
fn element_ids_become_anchors_into_the_markdown() {
    let html = r#"{"p": "<h1 id=\"top\">A</h1><p>intro</p><div class=\"m\" id=\"method-i-to_s\"><span>to_s</span> ()</div><p>Returns a string.</p>"}"#;
    let page = &parse_db(&demo(), html).unwrap()[0];
    assert!(
        !page.markdown.contains('\u{E000}') && !page.markdown.contains('\u{E001}'),
        "{:?}",
        page.markdown
    );
    let at = |id: &str| page.anchors.iter().find(|(a, _)| a == id).map(|(_, o)| *o).unwrap();
    assert!(
        page.markdown[at("method-i-to_s")..].starts_with("to\\_s"),
        "{:?}",
        &page.markdown[at("method-i-to_s")..]
    );
    assert!(page.markdown[..at("top")].trim_start_matches('#').trim().is_empty(), "{:?}", page.markdown);
    let chunks = chunk_page(page);
    assert!(chunks.iter().all(|c| !c.text.contains('\u{E000}')));
}

#[test]
fn heading_trails_are_plain_text() {
    let page = Page {
        docset: demo(),
        path: "p".into(),
        title: "p".into(),
        markdown: "# class `Hash`\n\n## [Public Methods](#public) \\*new\\*\n\ntext\n".into(),
        anchors: vec![],
    };
    let chunks = chunk_page(&page);
    assert_eq!(chunks[0].headings, ["class Hash", "Public Methods *new*"]);
}

#[test]
fn an_id_on_a_wrapper_moves_to_the_heading_inside_it() {
    let html = r#"<h1>Manual</h1><p>Intro.</p><section id="select"> <h3> <code>select(f)</code> </h3> <p>Keeps some inputs.</p></section><section id="other"><h3>other</h3><p>More.</p></section><div id="note"><p>Not a heading.</p></div>"#;
    let db = serde_json::json!({ "index": html }).to_string();
    let page = parse_db(&demo(), &db).unwrap().remove(0);
    let select = page.section("select").unwrap();
    assert!(select.starts_with("### "), "{select}");
    assert!(select.contains("Keeps some inputs.") && !select.contains("More."), "{select}");
    let paths: Vec<_> = chunk_page(&page).into_iter().map(|c| c.path).collect();
    assert_eq!(paths, ["index", "index#select", "index#other"]);
    assert!(page.section("note").unwrap().contains("Not a heading."));
}

#[test]
fn an_id_at_the_end_of_a_paragraph_stays_there() {
    let html = r#"<h1>P</h1><h2 id="a">A</h2><p>Some text<a id="fn1"></a></p><h2 id="b">B</h2><p>b</p>"#;
    let db = serde_json::json!({ "p": html }).to_string();
    let page = parse_db(&demo(), &db).unwrap().remove(0);
    let paths: Vec<_> = chunk_page(&page).into_iter().map(|c| c.path).collect();
    assert_eq!(paths, ["p#a", "p#b"]);
    assert_ne!(page.anchor("fn1"), page.anchor("b"));
}
