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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
        self.section_until(id, |_| false)
    }

    pub fn section_until(&self, id: &str, stops: impl Fn(&str) -> bool) -> Option<&str> {
        let md = self.markdown.as_str();
        let at = self.anchor(id)?.min(md.len());
        let start = md[..at].rfind('\n').map_or(0, |i| i + 1);
        let first = md[start..].find('\n').map_or(md.len(), |i| start + i + 1);
        let own = heading_level(&md[start..first]);
        let stop = match own {
            Some(_) => md.len(),
            None => self
                .anchors
                .iter()
                .filter(|(a, o)| *o >= first && *o <= md.len() && stops(a))
                .map(|(_, o)| *o)
                .min()
                .map_or(md.len(), |o| md[..o].rfind('\n').map_or(0, |i| i + 1)),
        };
        let level = own.unwrap_or(6);
        let mut pos = first;
        let mut fence: Option<Fence> = None;
        while pos < stop {
            let rest = &md[pos..];
            let line = rest.split('\n').next().unwrap_or(rest);
            match fence {
                Some(f) => {
                    if f.closes(line) {
                        fence = None;
                    }
                }
                None => {
                    fence = Fence::open(line);
                    if fence.is_none() && heading_level(line).is_some_and(|l| l <= level) {
                        break;
                    }
                }
            }
            pos += (line.len() + 1).min(rest.len());
        }
        Some(md[start..pos.min(stop).max(start)].trim_end())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fence {
    mark: u8,
    len: usize,
}

impl Fence {
    pub fn open(line: &str) -> Option<Self> {
        let t = line.trim_start();
        let mark = *t.as_bytes().first()?;
        let len = t.bytes().take_while(|&b| b == mark).count();
        (matches!(mark, b'`' | b'~') && len >= 3).then_some(Self { mark, len })
    }

    pub fn closes(self, line: &str) -> bool {
        let t = line.trim();
        t.len() >= self.len && t.bytes().all(|b| b == self.mark)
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

pub fn heading_level(line: &str) -> Option<usize> {
    let level = line.bytes().take_while(|&b| b == b'#').count();
    ((1..=6).contains(&level) && line[level..].starts_with([' ', '\t'])).then_some(level)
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

    fn page(md: &str, anchors: &[(&str, &str)]) -> Page {
        let anchors = anchors.iter().map(|(a, at)| (a.to_string(), md.find(at).unwrap())).collect();
        Page { markdown: md.into(), anchors, ..Default::default() }
    }

    #[test]
    fn section_ignores_other_fence_markers_inside_a_fence() {
        let md = "## A\n\n```\n~~~\n```\n\nafter\n\n## B\n\nb\n";
        let p = page(md, &[("a", "A\n"), ("b", "B\n")]);
        let a = p.section("a").unwrap();
        assert!(a.contains("after") && !a.contains("## B"), "{a}");
        let md = "## A\n\n````\n```\n## not a heading\n```\n````\n\n## B\n";
        let a = page(md, &[("a", "A\n")]).section("a").unwrap().to_string();
        assert!(a.contains("not a heading") && !a.contains("## B"), "{a}");
    }

    #[test]
    fn section_ends_at_a_heading_after_a_tab() {
        let md = "##\tA\n\na\n\n##\tB\n\nb\n";
        let a = page(md, &[("a", "A\n")]).section("a").unwrap().to_string();
        assert!(a.contains('a') && !a.contains('B'), "{a}");
    }

    #[test]
    fn section_of_an_anchor_outside_headings_ends_at_the_next_stop_anchor() {
        let md = "## Functions\n\nlen(s)\n\nReturns the length.\n\nsource\n\nabs(x)\n\nReturns the absolute value.\n\n## Next\n";
        let p = page(md, &[("len", "len(s)"), ("len-source", "source"), ("abs", "abs(x)")]);
        let stops = |a: &str| a == "len" || a == "abs";
        let len = p.section_until("len", stops).unwrap();
        assert!(
            len.contains("Returns the length.") && len.contains("source") && !len.contains("abs(x)"),
            "{len}"
        );
        let abs = p.section_until("abs", stops).unwrap();
        assert!(abs.contains("absolute") && !abs.contains("## Next"), "{abs}");
        assert!(p.section("len").unwrap().contains("abs(x)"));
    }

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
