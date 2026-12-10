pub mod fusion;
pub mod symbols;

#[cfg(feature = "conformance")]
pub mod conformance;

use async_trait::async_trait;
use dq_core::{Chunk, ChunkId, DocsetId};
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("operation not supported by backend `{backend}`: {what}")]
    Unsupported { backend: &'static str, what: &'static str },
    #[error("backend error: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub lexical: bool,
    pub vector: bool,
    pub native_hybrid: bool,
    pub own_embedder: bool,
    pub code_search: bool,
    pub embedded: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Lexical,
    Vector,
    Hybrid,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Query {
    pub text: String,
    pub docsets: Vec<DocsetId>,
    pub limit: usize,
    pub mode: Mode,
    pub vector: Option<Vec<f32>>,
}

impl Query {
    pub fn lexical(text: impl Into<String>, limit: usize) -> Self {
        Self { text: text.into(), limit, ..Self::default() }
    }

    pub fn in_docsets(mut self, docsets: impl IntoIterator<Item = DocsetId>) -> Self {
        self.docsets = docsets.into_iter().collect();
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hit {
    pub chunk: ChunkId,
    pub docset: DocsetId,
    pub path: String,
    pub headings: Vec<String>,
    pub text: String,
    pub score: f32,
}

#[async_trait]
pub trait SearchBackend: Send + Sync {
    fn id(&self) -> &'static str;
    fn capabilities(&self) -> Capabilities;

    async fn index(&self, chunks: &[Chunk]) -> Result<()>;
    async fn remove(&self, docset: &DocsetId) -> Result<()>;
    async fn search(&self, query: &Query) -> Result<Vec<Hit>>;

    async fn get(&self, docset: &DocsetId, ids: &[ChunkId]) -> Result<Vec<Hit>> {
        let _ = (docset, ids);
        Err(Error::Unsupported { backend: self.id(), what: "get" })
    }

    async fn replace(&self, docset: &DocsetId, chunks: &[Chunk]) -> Result<()> {
        self.remove(docset).await?;
        self.index(chunks).await
    }
}
