use dq_core::{Chunk, ChunkId, Docset, DocsetId, Entry, Page};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid DevDocs JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("failed to convert HTML of `{path}`: {message}")]
    Html { path: String, message: String },
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Deserialize)]
pub struct DocsJsonItem {
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub release: Option<String>,
    pub mtime: u64,
    #[serde(default)]
    pub attribution: Option<String>,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub db_size: u64,
}

#[derive(Debug, Clone)]
pub struct Catalog {
    pub items: Vec<DocsJsonItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotFound {
    pub query: String,
    pub suggestions: Vec<String>,
}

impl Catalog {
    pub fn parse(json: &str) -> Result<Self> {
        Ok(Self { items: parse_docs_list(json)? })
    }

    pub fn resolve(&self, query: &str) -> std::result::Result<&DocsJsonItem, NotFound> {
        let q = query.trim().to_lowercase();
        if let Some(item) = self.items.iter().find(|i| i.slug == q) {
            return Ok(item);
        }
        if let Some(item) = self.items.iter().find(|i| rank(i, &q) == Some(0)) {
            return Ok(item);
        }
        let suggestions = self.search(&q, 5).into_iter().map(|i| i.slug.clone()).collect();
        Err(NotFound { query: query.trim().to_string(), suggestions })
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<&DocsJsonItem> {
        let q = query.trim().to_lowercase();
        let mut hits: Vec<(u8, usize, &DocsJsonItem)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(n, i)| if q.is_empty() { Some((0, n, i)) } else { rank(i, &q).map(|r| (r, n, i)) })
            .collect();
        hits.sort_by_key(|(r, n, _)| (*r, *n));
        hits.into_iter().take(limit).map(|(_, _, i)| i).collect()
    }
}

impl DocsJsonItem {
    pub fn base(&self) -> &str {
        self.slug.split('~').next().unwrap_or(&self.slug)
    }
}

fn rank(item: &DocsJsonItem, q: &str) -> Option<u8> {
    let name = item.name.to_lowercase();
    let keys = [item.slug.as_str(), item.base(), name.as_str(), item.alias.as_deref().unwrap_or("")];
    let keys = keys.iter().filter(|k| !k.is_empty());
    keys.filter_map(|k| {
        if *k == q {
            Some(0)
        } else if k.starts_with(q) {
            Some(1)
        } else if k.contains(q) {
            Some(2)
        } else {
            None
        }
    })
    .min()
}

impl DocsJsonItem {
    pub fn to_docset(&self) -> Docset {
        Docset {
            id: DocsetId::new(&self.slug),
            name: self.name.clone(),
            version: non_empty(&self.version),
            release: self.release.as_deref().and_then(non_empty),
            attribution: self.attribution.as_deref().and_then(non_empty),
            source: None,
        }
    }
}

fn non_empty(s: &str) -> Option<String> {
    (!s.trim().is_empty()).then(|| s.to_string())
}

pub fn parse_docs_list(json: &str) -> Result<Vec<DocsJsonItem>> {
    Ok(serde_json::from_str(json)?)
}

#[derive(Deserialize)]
struct IndexJson {
    entries: Vec<IndexEntry>,
}

#[derive(Deserialize)]
struct IndexEntry {
    name: String,
    path: String,
    #[serde(rename = "type")]
    kind: String,
}

pub fn parse_index(docset: &DocsetId, json: &str) -> Result<Vec<Entry>> {
    let index: IndexJson = serde_json::from_str(json)?;
    Ok(index
        .entries
        .into_iter()
        .map(|e| Entry { docset: docset.clone(), name: e.name, path: e.path, kind: e.kind })
        .collect())
}

pub fn parse_db(docset: &DocsetId, json: &str) -> Result<Vec<Page>> {
    let db: BTreeMap<String, String> = serde_json::from_str(json)?;
    db.into_iter().map(|(path, html)| html_page(docset, &path, &html)).collect()
}

pub fn html_page(docset: &DocsetId, path: &str, html: &str) -> Result<Page> {
    let converted = htmd::convert(fence_pre(&mark_ids(html)))
        .map_err(|e| Error::Html { path: path.to_string(), message: e.to_string() })?;
    let (markdown, anchors) = extract_anchors(&converted);
    let title = markdown
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(|t| t.trim().to_string())
        .unwrap_or_else(|| path.to_string());
    let mut page = Page { docset: docset.clone(), path: path.to_string(), title, markdown, anchors };
    anchors_onto_headings(&mut page);
    Ok(page)
}

pub fn anchors_onto_headings(page: &mut Page) {
    for (_, at) in page.anchors.iter_mut() {
        *at = onto_heading(&page.markdown, *at);
    }
}

pub fn chunk_page(page: &Page) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut trail: Vec<(usize, String, Option<String>)> = Vec::new();
    let mut section = String::new();
    let mut has_body = false;
    let mut fence: Option<dq_core::Fence> = None;

    let mut flush = |trail: &[(usize, String, Option<String>)], section: &mut String, has_body: &mut bool| {
        if *has_body {
            let text = section.trim().to_string();
            let path = match trail.iter().rev().find_map(|(_, _, a)| a.as_deref()) {
                Some(anchor) => format!("{}#{anchor}", page.path),
                None => page.path.clone(),
            };
            chunks.push(Chunk {
                id: ChunkId::for_text(&text),
                docset: page.docset.clone(),
                path,
                headings: trail.iter().map(|(_, h, _)| h.clone()).collect(),
                text,
            });
        }
        section.clear();
        *has_body = false;
    };

    let mut start = 0;
    for raw in page.markdown.split_inclusive('\n') {
        let line_start = start;
        start += raw.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        if let Some(f) = fence {
            if f.closes(line) {
                fence = None;
            }
        } else if let Some(f) = dq_core::Fence::open(line) {
            fence = Some(f);
        } else if let Some((level, heading)) = parse_heading(line) {
            flush(&trail, &mut section, &mut has_body);
            while trail.last().is_some_and(|(l, _, _)| *l >= level) {
                trail.pop();
            }
            let anchor = page
                .anchors
                .iter()
                .find(|(_, at)| (line_start..=line_start + line.len()).contains(at))
                .map(|(a, _)| a.clone());
            trail.push((level, heading, anchor));
            section.push_str(line);
            section.push('\n');
            continue;
        }
        if !line.trim().is_empty() {
            has_body = true;
        }
        section.push_str(line);
        section.push('\n');
    }
    flush(&trail, &mut section, &mut has_body);
    chunks
}

fn parse_heading(line: &str) -> Option<(usize, String)> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let text = dq_core::plain_inline(rest.trim().trim_end_matches('#').trim());
    let text = text.replace('`', "").trim().to_string();
    (!text.is_empty()).then_some((level, text))
}

fn fence_pre(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 64);
    let mut rest = html;
    while let Some(start) = rest.find("<pre") {
        let after = &rest[start + 4..];
        if !after.starts_with(['>', ' ', '\n', '\t']) {
            out.push_str(&rest[..start + 4]);
            rest = after;
            continue;
        }
        let Some(open_end) = after.find('>') else { break };
        let Some(close) = after[open_end + 1..].find("</pre>") else { break };
        let attrs = &after[..open_end];
        let body = &after[open_end + 1..open_end + 1 + close];
        out.push_str(&rest[..start]);
        if body.trim_start().starts_with("<code") {
            out.push_str(&rest[start..start + 4 + open_end + 1 + close + 6]);
        } else {
            let lang = attr(attrs, "data-language").unwrap_or_default();
            out.push_str(&format!("<pre><code class=\"language-{lang}\">{body}</code></pre>"));
        }
        rest = &after[open_end + 1 + close + 6..];
    }
    out.push_str(rest);
    out
}

fn attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let key = format!("{name}=\"");
    let start = attrs.find(&key)? + key.len();
    let len = attrs[start..].find('"')?;
    Some(&attrs[start..start + len])
}

const MARK_START: char = '\u{E000}';
const MARK_END: char = '\u{E001}';

fn mark_ids(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 256);
    let mut rest = html;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        let tag_src = &rest[lt..];
        let Some(gt) = tag_src.find('>') else {
            out.push_str(tag_src);
            return out;
        };
        let tag = &tag_src[..=gt];
        out.push_str(tag);
        if !tag.starts_with("</")
            && let Some(id) = attr(tag, " id")
        {
            out.push(MARK_START);
            out.push_str(id);
            out.push(MARK_END);
        }
        rest = &tag_src[gt + 1..];
    }
    out.push_str(rest);
    out
}

fn onto_heading(md: &str, at: usize) -> usize {
    let line_start = md[..at].rfind('\n').map_or(0, |i| i + 1);
    if !md[line_start..at].trim().is_empty() {
        return at;
    }
    let rest = &md[at..];
    let gap = rest.len() - rest.trim_start().len();
    let line = &rest[gap..];
    let level = line.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&level) && line[level..].starts_with([' ', '\t']) { at + gap + level + 1 } else { at }
}

fn extract_anchors(md: &str) -> (String, Vec<(String, usize)>) {
    let mut out = String::with_capacity(md.len());
    let mut anchors = Vec::new();
    let mut rest = md;
    while let Some(start) = rest.find(MARK_START) {
        out.push_str(&rest[..start]);
        let after = &rest[start + MARK_START.len_utf8()..];
        let Some(end) = after.find(MARK_END) else {
            rest = after;
            continue;
        };
        anchors.push((after[..end].replace('\\', ""), out.len()));
        rest = &after[end + MARK_END.len_utf8()..];
    }
    out.push_str(rest);
    (out, anchors)
}
