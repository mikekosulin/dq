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
}

impl DocsJsonItem {
    pub fn to_docset(&self) -> Docset {
        Docset {
            id: DocsetId::new(&self.slug),
            name: self.name.clone(),
            version: non_empty(&self.version),
            release: self.release.as_deref().and_then(non_empty),
            attribution: self.attribution.as_deref().and_then(non_empty),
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
    db.into_iter()
        .map(|(path, html)| {
            let markdown = htmd::convert(&html)
                .map_err(|e| Error::Html { path: path.clone(), message: e.to_string() })?;
            let title = markdown
                .lines()
                .find_map(|l| l.strip_prefix("# "))
                .map(|t| t.trim().to_string())
                .unwrap_or_else(|| path.clone());
            Ok(Page { docset: docset.clone(), path, title, markdown })
        })
        .collect()
}

pub fn chunk_page(page: &Page) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut trail: Vec<(usize, String)> = Vec::new();
    let mut section = String::new();
    let mut has_body = false;
    let mut fence: Option<&str> = None;

    let mut flush = |trail: &[(usize, String)], section: &mut String, has_body: &mut bool| {
        if *has_body {
            let text = section.trim().to_string();
            chunks.push(Chunk {
                id: ChunkId::for_text(&text),
                docset: page.docset.clone(),
                path: page.path.clone(),
                headings: trail.iter().map(|(_, h)| h.clone()).collect(),
                text,
            });
        }
        section.clear();
        *has_body = false;
    };

    for line in page.markdown.lines() {
        let trimmed = line.trim_start();
        if let Some(open) = fence {
            if trimmed.starts_with(open) {
                fence = None;
            }
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(&trimmed[..3]);
        } else if let Some((level, heading)) = parse_heading(line) {
            flush(&trail, &mut section, &mut has_body);
            while trail.last().is_some_and(|(l, _)| *l >= level) {
                trail.pop();
            }
            trail.push((level, heading));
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
    let text = rest.trim().trim_end_matches('#').trim();
    (!text.is_empty()).then(|| (level, text.to_string()))
}
