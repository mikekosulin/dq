use anyhow::{Context, Result, bail};
use dq_core::{DocsetId, Entry, Page};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Docs {
    pub pages: Vec<Page>,
    pub entries: Vec<Entry>,
}

struct Heading {
    level: usize,
    text: String,
    start: usize,
    end: usize,
}

fn headings(md: &str) -> Vec<Heading> {
    let mut out = Vec::new();
    let mut fence: Option<&str> = None;
    let mut start = 0;
    for raw in md.split_inclusive('\n') {
        let line_start = start;
        start += raw.len();
        let line = raw.trim_end_matches(['\n', '\r']);
        let trimmed = line.trim_start();
        if let Some(open) = fence {
            if trimmed.starts_with(open) {
                fence = None;
            }
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(&trimmed[..3]);
            continue;
        }
        let level = line.bytes().take_while(|&b| b == b'#').count();
        if !(1..=6).contains(&level) || !line[level..].starts_with([' ', '\t']) {
            continue;
        }
        let text = dq_core::plain_inline(line[level..].trim().trim_end_matches('#').trim()).replace('`', "");
        let text = text.trim().to_string();
        if !text.is_empty() {
            out.push(Heading { level, text, start: line_start, end: line_start + line.len() });
        }
    }
    out
}

fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter_map(|c| match c {
            c if c.is_alphanumeric() || c == '_' || c == '-' => Some(c),
            ' ' => Some('-'),
            _ => None,
        })
        .collect()
}

fn split_front_matter(text: &str) -> (Option<String>, &str) {
    let Some(rest) = text.strip_prefix("---\n").or_else(|| text.strip_prefix("---\r\n")) else {
        return (None, text);
    };
    let Some(end) = rest.find("\n---") else { return (None, text) };
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']);
    let title = rest[..end].lines().find_map(|l| l.strip_prefix("title:")).map(|t| {
        let t = t.trim();
        t.trim_matches(|c| c == '"' || c == '\'').to_string()
    });
    (title.filter(|t| !t.is_empty()), body)
}

fn last_segment(path: &str) -> String {
    path.rsplit('/').next().unwrap_or(path).to_string()
}

pub fn markdown_page(docset: &DocsetId, path: &str, text: &str) -> Page {
    let (front_title, body) = split_front_matter(text);
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut anchors = Vec::new();
    let found = headings(body);
    for h in &found {
        let base = slug(&h.text);
        if base.is_empty() {
            continue;
        }
        let n = seen.entry(base.clone()).or_default();
        let anchor = if *n == 0 { base } else { format!("{base}-{n}") };
        *n += 1;
        anchors.push((anchor, h.start + h.level + 1));
    }
    let title = found
        .iter()
        .find(|h| h.level == 1)
        .map(|h| h.text.clone())
        .or(front_title)
        .unwrap_or_else(|| last_segment(path));
    Page { docset: docset.clone(), path: path.to_string(), title, markdown: body.to_string(), anchors }
}

pub fn entries(page: &Page) -> Vec<Entry> {
    let mut out = vec![Entry {
        docset: page.docset.clone(),
        name: page.title.clone(),
        path: page.path.clone(),
        kind: "Pages".into(),
    }];
    for h in headings(&page.markdown).into_iter().filter(|h| (2..=3).contains(&h.level)) {
        if let Some((anchor, _)) = page.anchors.iter().find(|(_, at)| (h.start..=h.end).contains(at)) {
            out.push(Entry {
                docset: page.docset.clone(),
                name: h.text,
                path: format!("{}#{anchor}", page.path),
                kind: "Sections".into(),
            });
        }
    }
    out
}

const SKIP: &[&str] = &["node_modules", "target"];

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || SKIP.contains(&name.as_ref()) {
            continue;
        }
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(&entry.path(), out)?;
        } else if kind.is_file() {
            out.push(entry.path());
        }
    }
    Ok(())
}

pub fn load_dir(docset: &DocsetId, dir: &Path) -> Result<Docs> {
    let mut files = Vec::new();
    walk(dir, &mut files)?;
    let mut pages = BTreeMap::new();
    for file in files {
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or_default().to_lowercase();
        let rel = file.strip_prefix(dir)?.with_extension("");
        let path: Vec<_> = rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        let path = path.join("/");
        let read = || fs::read(&file).map(|b| String::from_utf8_lossy(&b).into_owned());
        let page = match ext.as_str() {
            "md" | "markdown" | "mdx" => markdown_page(docset, &path, &read()?),
            "html" | "htm" => dq_ingest_devdocs::html_page(docset, &path, &read()?)?,
            _ => continue,
        };
        pages.insert(path, page);
    }
    if pages.is_empty() {
        bail!("no Markdown or HTML files in {}", dir.display());
    }
    let pages: Vec<Page> = pages.into_values().collect();
    let entries = pages.iter().flat_map(entries).collect();
    Ok(Docs { pages, entries })
}
