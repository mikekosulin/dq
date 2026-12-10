use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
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
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Docset {
    pub id: DocsetId,
    pub name: String,
    pub version: Option<String>,
    pub release: Option<String>,
    pub attribution: Option<String>,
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

pub fn normalize_text(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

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
