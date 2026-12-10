use crate::input::Input;
use dq_core::DocsetId;
use dq_ingest_devdocs::{Catalog, DocsJsonItem};

pub const POPULAR: &[&str] = &[
    "javascript",
    "typescript",
    "python",
    "rust",
    "go",
    "node",
    "react",
    "html",
    "css",
    "dom",
    "http",
    "git",
    "bash",
    "docker",
    "postgresql",
    "sqlite",
];

#[derive(Default)]
pub struct Library {
    pub input: Input,
    pub catalog: Option<Catalog>,
    pub installed: Vec<DocsetId>,
    pub stale: Vec<DocsetId>,
    pub suggested: Vec<String>,
    pub selected: usize,
    pub welcome: bool,
    pub dir: std::path::PathBuf,
    pub filtering: bool,
    pub confirm: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Available,
    Installed,
    Stale,
}

impl Library {
    pub fn state(&self, slug: &str) -> State {
        if self.stale.iter().any(|d| d.as_str() == slug) {
            State::Stale
        } else if self.installed.iter().any(|d| d.as_str() == slug) {
            State::Installed
        } else {
            State::Available
        }
    }

    pub fn item(&self, slug: &str) -> Option<&DocsJsonItem> {
        self.catalog.as_ref()?.items.iter().find(|i| i.slug == slug)
    }

    pub fn missing_suggestions(&self) -> Vec<String> {
        self.suggested.iter().filter(|s| self.state(s) == State::Available).cloned().collect()
    }

    pub fn rows(&self) -> Vec<&DocsJsonItem> {
        let Some(catalog) = &self.catalog else { return vec![] };
        let query = self.input.as_str().trim();
        if !query.is_empty() {
            return catalog.search(query, usize::MAX);
        }
        let popular = |i: &DocsJsonItem| {
            POPULAR.iter().position(|p| *p == i.base()).filter(|_| {
                catalog.items.iter().find(|x| x.base() == i.base()).is_some_and(|x| x.slug == i.slug)
            })
        };
        let rank = |i: &DocsJsonItem| -> (u8, usize) {
            if self.suggested.contains(&i.slug) {
                (0, 0)
            } else if self.state(&i.slug) != State::Available {
                (1, 0)
            } else if let Some(p) = popular(i) {
                (2, p)
            } else {
                (3, 0)
            }
        };
        let mut rows: Vec<(u8, usize, usize, &DocsJsonItem)> =
            catalog.items.iter().enumerate().map(|(n, i)| (rank(i).0, rank(i).1, n, i)).collect();
        rows.sort_by_key(|(a, b, n, _)| (*a, *b, *n));
        rows.into_iter().map(|(.., i)| i).collect()
    }

    pub fn current(&self) -> Option<&DocsJsonItem> {
        self.rows().get(self.selected).copied()
    }
}
