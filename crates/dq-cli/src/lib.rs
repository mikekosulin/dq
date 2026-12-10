pub mod cli;

use anyhow::{Context, Result};
use dq_core::{DocsetId, Entry};
use dq_ingest_devdocs::{chunk_page, parse_db, parse_index};
use dq_search::symbols::SymbolIndex;
use dq_search::{Hit, Query, SearchBackend};
use dq_search_tantivy::TantivyBackend;
use std::fs;
use std::path::{Path, PathBuf};

pub struct App {
    data: PathBuf,
    backend: TantivyBackend,
}

#[derive(Debug)]
pub struct ImportStats {
    pub entries: usize,
    pub pages: usize,
    pub chunks: usize,
}

#[derive(Debug)]
pub struct SearchResults {
    pub symbols: Vec<Entry>,
    pub chunks: Vec<Hit>,
}

impl App {
    pub fn open(data: &Path) -> Result<Self> {
        fs::create_dir_all(data.join("symbols"))
            .with_context(|| format!("creating data dir {}", data.display()))?;
        let backend = TantivyBackend::open(&data.join("index")).context("opening search index")?;
        Ok(Self { data: data.to_path_buf(), backend })
    }

    fn symbols_path(&self, docset: &DocsetId) -> PathBuf {
        self.data.join("symbols").join(format!("{docset}.json"))
    }

    pub async fn import_devdocs_dir(&self, slug: &str, src: &Path) -> Result<ImportStats> {
        let docset = DocsetId::new(slug);
        let read = |name: &str| {
            let p = src.join(name);
            fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))
        };
        let entries = parse_index(&docset, &read("index.json")?).context("parsing index.json")?;
        let pages = parse_db(&docset, &read("db.json")?).context("parsing db.json")?;
        let chunks: Vec<_> = pages.iter().flat_map(chunk_page).collect();

        self.backend.remove(&docset).await?;
        self.backend.index(&chunks).await?;
        fs::write(self.symbols_path(&docset), serde_json::to_vec(&entries)?).context("writing symbols")?;

        Ok(ImportStats { entries: entries.len(), pages: pages.len(), chunks: chunks.len() })
    }

    pub fn installed(&self) -> Result<Vec<DocsetId>> {
        let mut ids = Vec::new();
        for entry in fs::read_dir(self.data.join("symbols"))? {
            let path = entry?.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                ids.push(DocsetId::new(stem));
            }
        }
        ids.sort();
        Ok(ids)
    }

    fn load_symbols(&self, docsets: &[DocsetId]) -> Result<SymbolIndex> {
        let wanted = if docsets.is_empty() { self.installed()? } else { docsets.to_vec() };
        let mut entries = Vec::new();
        for d in wanted {
            let p = self.symbols_path(&d);
            if p.exists() {
                let mut e: Vec<Entry> = serde_json::from_slice(&fs::read(&p)?)
                    .with_context(|| format!("reading {}", p.display()))?;
                entries.append(&mut e);
            }
        }
        Ok(SymbolIndex::new(entries))
    }

    pub async fn search(&self, text: &str, docsets: &[DocsetId], limit: usize) -> Result<SearchResults> {
        let symbols = self
            .load_symbols(docsets)?
            .search(text, docsets, limit)
            .into_iter()
            .map(|h| h.entry.clone())
            .collect();
        let query = Query::lexical(text, limit).in_docsets(docsets.iter().cloned());
        let chunks = self.backend.search(&query).await?;
        Ok(SearchResults { symbols, chunks })
    }
}
