use async_trait::async_trait;
use dq_core::{Chunk, ChunkId, DocsetId};
use dq_search::{Capabilities, Error, Hit, Query, Result, SearchBackend};
use std::path::Path;
use std::sync::Mutex;
use tantivy::collector::TopDocs;
use tantivy::directory::MmapDirectory;
use tantivy::query::{BooleanQuery, Occur, QueryParser, TermQuery};
use tantivy::schema::{
    Field, IndexRecordOption, STORED, STRING, Schema, TextFieldIndexing, TextOptions, Value,
};
use tantivy::{Index, IndexReader, IndexWriter, ReloadPolicy, TantivyDocument, Term, doc};

const WRITER_HEAP: usize = 50_000_000;

#[derive(Clone, Copy)]
struct Fields {
    key: Field,
    docset: Field,
    chunk: Field,
    path: Field,
    heading: Field,
    title: Field,
    text: Field,
}

fn schema() -> (Schema, Fields) {
    let mut b = Schema::builder();
    let stemmed = TextOptions::default().set_indexing_options(
        TextFieldIndexing::default()
            .set_tokenizer("en_stem")
            .set_index_option(IndexRecordOption::WithFreqsAndPositions),
    );
    let fields = Fields {
        key: b.add_text_field("key", STRING),
        docset: b.add_text_field("docset", STRING | STORED),
        chunk: b.add_text_field("chunk", STORED),
        path: b.add_text_field("path", STORED),
        heading: b.add_text_field("heading", STORED),
        title: b.add_text_field("title", stemmed.clone()),
        text: b.add_text_field("text", stemmed.set_stored()),
    };
    (b.build(), fields)
}

pub struct TantivyBackend {
    index: Index,
    reader: IndexReader,
    write_lock: Mutex<()>,
    fields: Fields,
}

fn err(e: impl std::fmt::Display) -> Error {
    Error::Backend(e.to_string())
}

impl TantivyBackend {
    pub fn in_memory() -> Result<Self> {
        let (schema, fields) = schema();
        Self::from_index(Index::create_in_ram(schema), fields)
    }

    pub fn open(dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(dir).map_err(err)?;
        let (schema, fields) = schema();
        let directory = MmapDirectory::open(dir).map_err(err)?;
        Self::from_index(Index::open_or_create(directory, schema).map_err(err)?, fields)
    }

    fn from_index(index: Index, fields: Fields) -> Result<Self> {
        let reader = index.reader_builder().reload_policy(ReloadPolicy::Manual).try_into().map_err(err)?;
        Ok(Self { index, reader, write_lock: Mutex::new(()), fields })
    }

    fn add(&self, writer: &IndexWriter, chunks: &[Chunk]) -> Result<()> {
        let f = self.fields;
        for c in chunks {
            let k = key(&c.docset, &c.id);
            writer.delete_term(Term::from_field_text(f.key, &k));
            let mut d = doc!(
                f.key => k,
                f.docset => c.docset.as_str(),
                f.chunk => c.id.0.as_str(),
                f.path => c.path.as_str(),
                f.title => c.headings.join(" "),
                f.text => c.text.as_str(),
            );
            for h in &c.headings {
                d.add_text(f.heading, h);
            }
            writer.add_document(d).map_err(err)?;
        }
        Ok(())
    }

    fn hit(&self, searcher: &tantivy::Searcher, addr: tantivy::DocAddress, score: f32) -> Result<Hit> {
        let f = self.fields;
        let d: TantivyDocument = searcher.doc(addr).map_err(err)?;
        let text = |field| d.get_first(field).and_then(|v| v.as_str()).unwrap_or_default().to_string();
        Ok(Hit {
            chunk: ChunkId(text(f.chunk)),
            docset: DocsetId(text(f.docset)),
            path: text(f.path),
            headings: d.get_all(f.heading).filter_map(|v| v.as_str().map(str::to_string)).collect(),
            text: text(f.text),
            score,
        })
    }

    pub fn reload(&self) -> Result<()> {
        self.reader.reload().map_err(err)
    }

    fn writer(&self) -> Result<IndexWriter> {
        let mut wait = std::time::Duration::from_millis(20);
        loop {
            match self.index.writer(WRITER_HEAP) {
                Ok(w) => return Ok(w),
                Err(e) if busy(&e) && wait < std::time::Duration::from_secs(10) => {
                    std::thread::sleep(wait);
                    wait *= 2;
                }
                Err(e) => return Err(err(e)),
            }
        }
    }

    fn write(&self, op: impl Fn(&IndexWriter) -> Result<()>) -> Result<()> {
        let _guard = self.write_lock.lock().map_err(err)?;
        let mut wait = std::time::Duration::from_millis(20);
        loop {
            let mut writer = self.writer()?;
            op(&writer)?;
            let done = writer.commit().and_then(|_| writer.wait_merging_threads());
            match done {
                Ok(()) => return self.reload(),
                Err(e) if busy(&e) && wait < std::time::Duration::from_secs(5) => {
                    std::thread::sleep(wait);
                    wait *= 2;
                }
                Err(e) => return Err(err(e)),
            }
        }
    }
}

fn busy(e: &tantivy::TantivyError) -> bool {
    match e {
        tantivy::TantivyError::LockFailure(..) => true,
        tantivy::TantivyError::IoError(io) => io.kind() == std::io::ErrorKind::PermissionDenied,
        other => other.to_string().contains("Access is denied"),
    }
}

fn key(docset: &DocsetId, chunk: &ChunkId) -> String {
    format!("{docset}\0{chunk}")
}

#[async_trait]
impl SearchBackend for TantivyBackend {
    fn id(&self) -> &'static str {
        "tantivy"
    }

    fn capabilities(&self) -> Capabilities {
        Capabilities { lexical: true, embedded: true, ..Capabilities::default() }
    }

    async fn index(&self, chunks: &[Chunk]) -> Result<()> {
        self.write(|w| self.add(w, chunks))
    }

    async fn remove(&self, docset: &DocsetId) -> Result<()> {
        self.write(|w| {
            w.delete_term(Term::from_field_text(self.fields.docset, docset.as_str()));
            Ok(())
        })
    }

    async fn replace(&self, docset: &DocsetId, chunks: &[Chunk]) -> Result<()> {
        self.write(|w| {
            w.delete_term(Term::from_field_text(self.fields.docset, docset.as_str()));
            self.add(w, chunks)
        })
    }

    async fn search(&self, query: &Query) -> Result<Vec<Hit>> {
        let f = self.fields;
        if query.limit == 0 || query.text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let mut parser = QueryParser::for_index(&self.index, vec![f.title, f.text]);
        parser.set_field_boost(f.title, 2.0);
        let (text_query, _errors) = parser.parse_query_lenient(&query.text);

        let full: Box<dyn tantivy::query::Query> = if query.docsets.is_empty() {
            text_query
        } else {
            let docsets = query
                .docsets
                .iter()
                .map(|d| {
                    let term = Term::from_field_text(f.docset, d.as_str());
                    let q: Box<dyn tantivy::query::Query> =
                        Box::new(TermQuery::new(term, IndexRecordOption::Basic));
                    (Occur::Should, q)
                })
                .collect();
            Box::new(BooleanQuery::new(vec![
                (Occur::Must, text_query),
                (Occur::Must, Box::new(BooleanQuery::new(docsets))),
            ]))
        };

        let _ = self.reader.reload();
        let searcher = self.reader.searcher();
        let top = searcher.search(&full, &TopDocs::with_limit(query.limit).order_by_score()).map_err(err)?;
        top.into_iter().map(|(score, addr)| self.hit(&searcher, addr, score)).collect()
    }

    async fn get(&self, docset: &DocsetId, ids: &[ChunkId]) -> Result<Vec<Hit>> {
        let _ = self.reader.reload();
        let searcher = self.reader.searcher();
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let term = Term::from_field_text(self.fields.key, &key(docset, id));
            let q = TermQuery::new(term, IndexRecordOption::Basic);
            if let Some((_, addr)) =
                searcher.search(&q, &TopDocs::with_limit(1).order_by_score()).map_err(err)?.pop()
            {
                out.push(self.hit(&searcher, addr, 0.0)?);
            }
        }
        Ok(out)
    }
}
