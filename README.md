<h1><picture><source media="(prefers-color-scheme: dark)" srcset="docs/brand/banner-en.webp"><img alt="dq: like jq, but for docs" src="docs/brand/banner-en-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#status) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

**English** · [Español](docs/readme/README.es.md) · [Français](docs/readme/README.fr.md) · [Português](docs/readme/README.pt.md) · [Русский](docs/readme/README.ru.md) · [中文](docs/readme/README.zh.md) · [日本語](docs/readme/README.ja.md) · [한국어](docs/readme/README.ko.md)

dq finds documentation on your computer. It works without a network connection. It is for you and for your AI tools.

Type `push` and dq shows `Vec::push`. Type a question in plain words and dq shows the correct section. dq is one Rust binary. It has no account and no telemetry. Your queries stay on your computer.

- **Local models**: a small model in Ollama or LM Studio gets the exact text for the correct version. It does not have to guess the API.
- **No network**: dq works on a plane, on a train and in an isolated network. A docset is a set of files. You can copy it to a different computer.
- **Terminal users**: dq finds symbols as [DevDocs](https://devdocs.io) does. You do not leave the terminal.

### Status

**Prerelease.** We are testing the idea. There are no releases and no packages. Commands and file formats can change.

dq can do these tasks now:

- Import a [DevDocs](https://devdocs.io) docset from its `index.json` and `db.json` files.
- Find symbols: exact match, prefix, segment, substring and fuzzy match.
- Find text in the docs (BM25, [tantivy](https://github.com/quickwit-oss/tantivy)).

The `ddq` command is the same program as `dq`. Use `ddq` if your system already has a different `dq` command.

### Install from source

You must have the latest stable Rust.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

This command installs `dq` and `ddq` in `~/.cargo/bin`.

### Start

1. Download `index.json` and `db.json` of a docset from DevDocs into a directory, for example `./rust`. The files are at `https://documents.devdocs.io/rust/index.json` and `https://documents.devdocs.io/rust/db.json`.
2. Import the docset:

   ```bash
   dq import rust ./rust
   ```

3. Search:

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. Show the installed docsets:

   ```bash
   dq list
   ```

dq keeps its data in `~/.local/share/dq`. To use a different directory, set `--data` or `DQ_DATA`. For all commands, type `dq --help`.

### Structure

| Crate | Function |
|---|---|
| `dq-core` | Docsets, entries, pages and chunks. A chunk ID is a hash of its text. |
| `dq-ingest-devdocs` | Reads DevDocs JSON. Changes pages to Markdown. Divides pages into sections. |
| `dq-search` | The `SearchBackend` interface, symbol search, rank fusion and the tests that each backend must pass. |
| `dq-search-tantivy` | The built-in full-text backend. |
| `dq-cli` | The `dq` and `ddq` commands. |

A docset pack contains the docs, not the index of a search engine. Thus you can replace the backend and build a new index from the same pack.

**Licenses of the docs.** Each docset has its own license and attribution from its authors and DevDocs. `dq` itself has the [MIT](LICENSE) license.

Do you like dq? [Give it a star](https://github.com/mikekosulin/dq) · Do you have an idea or a bug? [Open an issue](https://github.com/mikekosulin/dq/issues/new/choose) · Did you find a vulnerability? [Report it privately](SECURITY.md)

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [AI policy](AI_POLICY.md) · [MIT](LICENSE)
