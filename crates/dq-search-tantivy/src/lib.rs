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
        text: b.add_text_field("text", stemmed),
    };
    (b.build(), fields)
}

pub struct TantivyBackend {
    index: Index,
    reader: IndexReader,
    writer: Mutex<IndexWriter>,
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
        let writer = index.writer(WRITER_HEAP).map_err(err)?;
        Ok(Self { index, reader, writer: Mutex::new(writer), fields })
    }

    fn commit(&self, writer: &mut IndexWriter) -> Result<()> {
        writer.commit().map_err(err)?;
        self.reader.reload().map_err(err)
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
        let f = self.fields;
        let mut writer = self.writer.lock().map_err(err)?;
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
        self.commit(&mut writer)
    }

    async fn remove(&self, docset: &DocsetId) -> Result<()> {
        let mut writer = self.writer.lock().map_err(err)?;
        writer.delete_term(Term::from_field_text(self.fields.docset, docset.as_str()));
        self.commit(&mut writer)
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

        let searcher = self.reader.searcher();
        let top = searcher.search(&full, &TopDocs::with_limit(query.limit)).map_err(err)?;
        top.into_iter()
            .map(|(score, addr)| {
                let d: TantivyDocument = searcher.doc(addr).map_err(err)?;
                let text =
                    |field| d.get_first(field).and_then(|v| v.as_str()).unwrap_or_default().to_string();
                Ok(Hit {
                    chunk: ChunkId(text(f.chunk)),
                    docset: DocsetId(text(f.docset)),
                    path: text(f.path),
                    headings: d.get_all(f.heading).filter_map(|v| v.as_str().map(str::to_string)).collect(),
                    score,
                })
            })
            .collect()
    }
}
