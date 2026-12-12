# Contributing

Thanks for helping. dq is a prerelease: the idea is being tried out, so the most useful contributions right now are ideas, use cases and bug reports. For code, open an issue first so we can agree on the approach. Security issues go through [SECURITY.md](SECURITY.md), not issues.

## Setup

You need the latest stable Rust (`rustup update stable`).

```bash
make test     # cargo test --workspace
make lint     # cargo clippy, warnings are errors
make fmt      # cargo fmt
make check    # format check + clippy + tests: what CI runs
```

## Crates

| Crate | Role |
|---|---|
| `dq-core` | Docsets, entries, pages and chunks. A chunk ID is a hash of its text. |
| `dq-ingest-devdocs` | Reads DevDocs JSON and the catalog. Changes pages to Markdown. Divides pages into sections. |
| `dq-ingest-files` | Reads your own docs: Markdown and HTML files, `llms.txt` and `llms-full.txt`. Makes anchors and symbols from the headings. |
| `dq-search` | The `SearchBackend` interface, symbol search, rank fusion and the tests that each backend must pass. |
| `dq-search-tantivy` | The built-in full-text backend. |
| `dq-app` | The application layer: install, update, search, pages. |
| `dq-mcp` | The MCP server. |
| `dq-tui` | The terminal interface and the Markdown renderer. |
| `dq-cli` | The `dq` and `ddq` commands. |
| `dq-testkit` | Test helpers: fixtures and a local DevDocs-like HTTP server. Not published. |

A docset pack contains the docs, not the index of a search engine. You can replace the backend and build a new index from the same data.

## Test first

Every change in behaviour starts with a failing test, then the code that makes it pass. Keep tests small and next to what they test; crate-level behaviour goes into `crates/<crate>/tests/`.

**New search backend?** Implement `dq_search::SearchBackend` in its own crate (`dq-search-<name>`) and run the shared suite from your tests:

```rust
#[tokio::test]
async fn passes_lexical_conformance() {
    let backend = MyBackend::new_empty();
    dq_search::conformance::run_lexical(&backend).await;
}
```

Packs and the rest of dq never depend on a backend's index format.

## Docs content

Test fixtures are tiny, hand-written docsets (`crates/dq-ingest-devdocs/tests/fixtures`). Don't commit real docsets: they are large and each has its own license.

## Pictures

The banners and the social preview are HTML pages in `tools/brand` (words per language in `strings.js`), rendered by headless Chrome:

```bash
make brand    # docs/brand: banners for every README language, og.png, logo.png
```

## Translations

The README exists in English, Spanish, French, Portuguese, Russian, Chinese, Japanese and Korean (`docs/readme`). Change the English one first; if you can, update the others in the same PR, otherwise say which ones need an update.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `ci:`, `deps:`. Breaking changes get `!`. Add a line to [CHANGELOG.md](CHANGELOG.md) under *Unreleased* for anything a user would notice.

By contributing you agree that your contribution is licensed under the [MIT License](LICENSE).
