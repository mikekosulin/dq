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
    let mut seen = HashMap::new();
    let mut anchors = Vec::new();
    let found = headings(body);
    for h in &found {
        let base = slug(&h.text);
        if !base.is_empty() {
            anchors.push((unique(&mut seen, base), h.start + h.level + 1));
        }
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
    Ok(Docs::from_pages(pages.into_values().collect()))
}

impl Docs {
    pub fn from_pages(pages: Vec<Page>) -> Self {
        let entries = pages.iter().flat_map(entries).collect();
        Self { pages, entries }
    }
}

fn unique(seen: &mut HashMap<String, usize>, base: String) -> String {
    let n = seen.entry(base.clone()).or_default();
    let out = if *n == 0 { base } else { format!("{base}-{n}") };
    *n += 1;
    out
}

pub fn split_full(docset: &DocsetId, text: &str) -> Vec<Page> {
    let tops: Vec<Heading> = headings(text).into_iter().filter(|h| h.level == 1).collect();
    let mut seen = HashMap::new();
    let mut pages = Vec::new();
    let first = tops.first().map_or(text.len(), |h| h.start);
    if !text[..first].trim().is_empty() {
        pages.push(markdown_page(docset, &unique(&mut seen, "index".into()), &text[..first]));
    }
    for (i, h) in tops.iter().enumerate() {
        let end = tops.get(i + 1).map_or(text.len(), |n| n.start);
        let base = Some(slug(&h.text)).filter(|s| !s.is_empty()).unwrap_or_else(|| "page".into());
        pages.push(markdown_page(docset, &unique(&mut seen, base), &text[h.start..end]));
    }
    pages
}

fn split_url(url: &str) -> Option<(&str, &str)> {
    let scheme = url.find("://")? + 3;
    let path = url[scheme..].find('/').map_or(url.len(), |i| scheme + i);
    Some((&url[..path], &url[path..]))
}

fn resolve(base: &str, link: &str) -> Option<String> {
    let link = link.split('#').next()?.trim();
    if link.is_empty() {
        return None;
    }
    if link.starts_with("http://") || link.starts_with("https://") {
        return Some(link.to_string());
    }
    let (origin, path) = split_url(base)?;
    if link.starts_with('/') {
        return Some(format!("{origin}{link}"));
    }
    let dir = &path[..path.rfind('/').map_or(0, |i| i + 1)];
    let dir = if dir.is_empty() { "/" } else { dir };
    Some(format!("{origin}{dir}{link}"))
}

const ASSETS: &[&str] = &[
    ".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".ico", ".pdf", ".zip", ".gz", ".tgz", ".mp4", ".mp3",
];

fn is_asset(url: &str) -> bool {
    let path = url_parts(url).1.to_lowercase();
    ASSETS.iter().any(|ext| path.ends_with(ext))
}

pub fn llms_links(text: &str, base: &str) -> Vec<String> {
    let origin = split_url(base).map(|(o, _)| o);
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("](") {
        rest = &rest[i + 2..];
        let Some(end) = rest.find(')') else { break };
        let target = rest[..end].split_whitespace().next().unwrap_or_default();
        if let Some(url) = resolve(base, target)
            && split_url(&url).map(|(o, _)| o) == origin
            && !is_asset(&url)
            && !out.contains(&url)
        {
            out.push(url);
        }
    }
    out
}

fn url_parts(url: &str) -> (&str, &str) {
    let url = url.split(['?', '#']).next().unwrap_or(url);
    split_url(url).unwrap_or(("", url))
}

pub fn page_path(url: &str, index: &str) -> String {
    let (origin, path) = url_parts(url);
    let (index_origin, index_path) = url_parts(index);
    let dir = &index_path[..index_path.rfind('/').map_or(0, |i| i + 1)];
    let path = match path.strip_prefix(dir) {
        Some(rest) if origin == index_origin && !dir.is_empty() => rest,
        _ => path,
    };
    let path = path.trim_matches('/');
    let path = [".md", ".mdx", ".html", ".htm", ".txt"]
        .iter()
        .find_map(|ext| path.strip_suffix(ext))
        .unwrap_or(path);
    let path = path.strip_suffix("/index").unwrap_or(path);
    if path.is_empty() { "index".into() } else { path.to_string() }
}

const HOST_PREFIXES: &[&str] = &["www", "docs", "doc", "developer", "developers", "api"];

pub fn name_from_url(url: &str) -> String {
    let host = split_url(url).map_or(url, |(o, _)| &o[o.find("://").map_or(0, |i| i + 3)..]);
    let host = host.split(':').next().unwrap_or(host).to_lowercase();
    let mut labels: Vec<&str> = host.split('.').collect();
    while labels.len() > 1 && HOST_PREFIXES.contains(&labels[0]) {
        labels.remove(0);
    }
    if labels.len() > 1 && labels.last().is_some_and(|l| l.chars().all(|c| c.is_ascii_alphabetic())) {
        labels.pop();
    }
    labels.join("-")
}

pub fn page_from_url(docset: &DocsetId, url: &str, index: &str, body: &str) -> Result<Page> {
    let path = page_path(url, index);
    let is_html = url.split(['?', '#']).next().is_some_and(|u| u.ends_with(".html") || u.ends_with(".htm"))
        || body.trim_start().starts_with('<');
    if is_html {
        Ok(dq_ingest_devdocs::html_page(docset, &path, body)?)
    } else {
        Ok(markdown_page(docset, &path, body))
    }
}

pub fn index_title(text: &str) -> Option<String> {
    headings(text).into_iter().find(|h| h.level == 1).map(|h| h.text)
}
