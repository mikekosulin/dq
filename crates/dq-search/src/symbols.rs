use dq_core::{DocsetId, Entry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchKind {
    Exact,
    Prefix,
    Segment,
    Substring,
    Fuzzy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolHit<'a> {
    pub entry: &'a Entry,
    pub kind: MatchKind,
}

#[derive(Debug, Default)]
pub struct SymbolIndex {
    entries: Vec<Entry>,
}

impl SymbolIndex {
    pub fn new(entries: Vec<Entry>) -> Self {
        Self { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn search(&self, query: &str, docsets: &[DocsetId], limit: usize) -> Vec<SymbolHit<'_>> {
        let query = query.trim();
        if query.is_empty() || limit == 0 {
            return Vec::new();
        }
        let mut hits: Vec<SymbolHit<'_>> = self
            .entries
            .iter()
            .filter(|e| docsets.is_empty() || docsets.contains(&e.docset))
            .filter_map(|entry| classify(&entry.name, query).map(|kind| SymbolHit { entry, kind }))
            .collect();
        hits.sort_by(|a, b| {
            a.kind
                .cmp(&b.kind)
                .then(a.entry.name.len().cmp(&b.entry.name.len()))
                .then_with(|| a.entry.name.cmp(&b.entry.name))
                .then_with(|| a.entry.docset.cmp(&b.entry.docset))
        });
        hits.truncate(limit);
        hits
    }
}

const SEPARATORS: &[char] = &[':', '.', '#', '/', ' ', '_', '-'];

pub fn classify(name: &str, query: &str) -> Option<MatchKind> {
    if let Some(kind) = classify_one(name, query) {
        return Some(kind);
    }
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.len() < 2 {
        return None;
    }
    words.iter().map(|w| classify_one(name, w)).collect::<Option<Vec<_>>>()?.into_iter().max()
}

fn classify_one(name: &str, query: &str) -> Option<MatchKind> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return None;
    }
    let name = name.to_lowercase();
    if name == query {
        return Some(MatchKind::Exact);
    }
    if name.starts_with(&query) {
        return Some(MatchKind::Prefix);
    }
    let mut substring = false;
    for (i, _) in name.match_indices(&query) {
        substring = true;
        if name[..i].ends_with(SEPARATORS) {
            return Some(MatchKind::Segment);
        }
    }
    if substring {
        return Some(MatchKind::Substring);
    }
    let name: Vec<char> = name.chars().collect();
    let query: Vec<char> = query.chars().collect();
    let window = query.len() * 2;
    (0..name.len())
        .filter(|&start| name[start] == query[0])
        .any(|start| {
            let mut q = 0;
            for (i, c) in name[start..].iter().enumerate() {
                if i >= window {
                    return false;
                }
                if *c == query[q] {
                    q += 1;
                    if q == query.len() {
                        return true;
                    }
                }
            }
            false
        })
        .then_some(MatchKind::Fuzzy)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(docset: &str, name: &str) -> Entry {
        Entry {
            docset: DocsetId::new(docset),
            name: name.into(),
            path: name.to_lowercase(),
            kind: "x".into(),
        }
    }

    fn names<'a>(hits: &'a [SymbolHit<'a>]) -> Vec<&'a str> {
        hits.iter().map(|h| h.entry.name.as_str()).collect()
    }

    #[test]
    fn classify_match_kinds() {
        assert_eq!(classify("Vec", "vec"), Some(MatchKind::Exact));
        assert_eq!(classify("Vec::push", "vec"), Some(MatchKind::Prefix));
        assert_eq!(classify("Vec::push", "push"), Some(MatchKind::Segment));
        assert_eq!(classify("Array.prototype.map", "map"), Some(MatchKind::Segment));
        assert_eq!(classify("useEffect", "effect"), Some(MatchKind::Substring));
        assert_eq!(classify("useEffect", "uef"), Some(MatchKind::Fuzzy));
        assert_eq!(classify("useEffect", "xyz"), None);
    }

    #[test]
    fn every_word_of_a_query_must_match() {
        let idx =
            SymbolIndex::new(vec![e("ruby", "Hash#merge"), e("ruby", "Hash::new"), e("ruby", "Array#merge")]);
        assert_eq!(names(&idx.search("hash merge", &[], 10)), ["Hash#merge"]);
        assert_eq!(classify("Hash#merge", "hash merge"), Some(MatchKind::Segment));
    }

    #[test]
    fn fuzzy_needs_the_letters_close_together() {
        assert_eq!(classify("Module#attr_reader", "mute"), None);
        assert_eq!(classify("Thread::Mutex", "mtx"), Some(MatchKind::Fuzzy));
    }

    #[test]
    fn empty_query_matches_nothing() {
        assert_eq!(classify("Vec", ""), None);
        let idx = SymbolIndex::new(vec![e("rust", "Vec")]);
        assert!(idx.search("", &[], 10).is_empty());
        assert!(idx.search("   ", &[], 10).is_empty());
    }

    #[test]
    fn ranks_by_match_kind_then_length() {
        let idx = SymbolIndex::new(vec![
            e("rust", "VecDeque::push_back"),
            e("rust", "Vec::push"),
            e("rust", "push"),
            e("rust", "pushd"),
            e("rust", "p_u_s_h"),
        ]);
        let hits = idx.search("push", &[], 10);
        assert_eq!(names(&hits), ["push", "pushd", "Vec::push", "VecDeque::push_back", "p_u_s_h"]);
        assert_eq!(hits[0].kind, MatchKind::Exact);
        assert_eq!(hits[4].kind, MatchKind::Fuzzy);
    }

    #[test]
    fn is_case_insensitive_and_trims_query() {
        let idx = SymbolIndex::new(vec![e("react", "useEffect")]);
        assert_eq!(names(&idx.search("  USEEFFECT ", &[], 10)), ["useEffect"]);
    }

    #[test]
    fn filters_by_docset_and_respects_limit() {
        let idx = SymbolIndex::new(vec![e("rust", "map"), e("js", "map"), e("js", "mapper")]);
        let hits = idx.search("map", &[DocsetId::new("js")], 10);
        assert!(hits.iter().all(|h| h.entry.docset.as_str() == "js"));
        assert_eq!(hits.len(), 2);
        assert_eq!(idx.search("map", &[], 1).len(), 1);
    }

    #[test]
    fn equal_names_order_by_docset() {
        let idx = SymbolIndex::new(vec![e("rust", "map"), e("js", "map")]);
        let hits = idx.search("map", &[], 10);
        let docsets: Vec<_> = hits.iter().map(|h| h.entry.docset.as_str()).collect();
        assert_eq!(docsets, ["js", "rust"]);
    }
}
