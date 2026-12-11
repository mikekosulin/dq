use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DocsetId(pub String);

impl DocsetId {
    pub fn new(slug: impl Into<String>) -> Self {
        Self(slug.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DocsetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Docset {
    pub id: DocsetId,
    pub name: String,
    pub version: Option<String>,
    pub release: Option<String>,
    pub attribution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl Docset {
    pub fn title(&self) -> String {
        match &self.release {
            Some(r) => format!("{} {r}", self.name),
            None => self.name.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub docset: DocsetId,
    pub name: String,
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Page {
    pub docset: DocsetId,
    pub path: String,
    pub title: String,
    pub markdown: String,
    #[serde(default)]
    pub anchors: Vec<(String, usize)>,
}

impl Page {
    pub fn anchor(&self, id: &str) -> Option<usize> {
        self.anchors.iter().find(|(a, _)| a == id).map(|(_, o)| *o)
    }

    pub fn section(&self, id: &str) -> Option<&str> {
        let md = self.markdown.as_str();
        let start = md[..self.anchor(id)?.min(md.len())].rfind('\n').map_or(0, |i| i + 1);
        let level = heading_level(&md[start..]).unwrap_or(usize::MAX);
        let mut pos = start + md[start..].find('\n').map_or(md.len() - start, |i| i + 1);
        let mut fence = false;
        while pos < md.len() {
            let rest = &md[pos..];
            let line = rest.split('\n').next().unwrap_or(rest);
            let trimmed = line.trim_start();
            if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
                fence = !fence;
            } else if !fence && heading_level(line).is_some_and(|l| l <= level.min(6)) {
                break;
            }
            pos += (line.len() + 1).min(rest.len());
        }
        Some(md[start..pos].trim_end())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChunkId(pub String);

impl ChunkId {
    pub fn for_text(text: &str) -> Self {
        let hash = blake3::hash(normalize_text(text).as_bytes());
        Self(hash.to_hex()[..32].to_string())
    }
}

impl fmt::Display for ChunkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chunk {
    pub id: ChunkId,
    pub docset: DocsetId,
    pub path: String,
    pub headings: Vec<String>,
    pub text: String,
}

fn heading_level(line: &str) -> Option<usize> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    ((1..=6).contains(&level) && line[level..].starts_with(' ')).then_some(level)
}

pub fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn plain_inline(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut code = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '`' {
            code = !code;
        } else if !code && c == '\\' && chars.get(i + 1).is_some_and(|n| n.is_ascii_punctuation()) {
            out.push(chars[i + 1]);
            i += 2;
            continue;
        } else if !code
            && c == '['
            && let Some((text, next)) = link(&chars, i)
        {
            out.push_str(&plain_inline(&text));
            i = next;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn link(chars: &[char], start: usize) -> Option<(String, usize)> {
    let close = (start + 1..chars.len()).find(|&j| chars[j] == ']')?;
    if chars.get(close + 1) != Some(&'(') {
        return None;
    }
    let end = (close + 2..chars.len()).find(|&j| chars[j] == ')')?;
    Some((chars[start + 1..close].iter().collect(), end + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docset_id_display_respects_width() {
        assert_eq!(format!("[{:<4}]", DocsetId::new("go")), "[go  ]");
    }

    #[test]
    fn docset_title_adds_release() {
        let mut d = Docset { id: DocsetId::new("x"), name: "X".into(), ..Default::default() };
        assert_eq!(d.title(), "X");
        d.release = Some("1.2".into());
        assert_eq!(d.title(), "X 1.2");
    }

    #[test]
    fn normalize_collapses_whitespace_and_trims() {
        assert_eq!(normalize_text("  a \n\n b\t c  "), "a b c");
    }

    #[test]
    fn chunk_id_is_deterministic() {
        assert_eq!(ChunkId::for_text("hello world"), ChunkId::for_text("hello world"));
    }

    #[test]
    fn chunk_id_ignores_whitespace_differences() {
        assert_eq!(ChunkId::for_text("hello   world\n"), ChunkId::for_text("hello world"));
    }

    #[test]
    fn chunk_id_differs_for_different_text() {
        assert_ne!(ChunkId::for_text("hello"), ChunkId::for_text("world"));
    }

    #[test]
    fn chunk_id_is_short_hex() {
        let id = ChunkId::for_text("x");
        assert_eq!(id.0.len(), 32);
        assert!(id.0.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
