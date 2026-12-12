# Changelog

Versions follow [Semantic Versioning](https://semver.org). Before 1.0 a minor version may break things; each break is listed under **Breaking** with what to do instead.

## Unreleased

## 0.2.0 — 2026-12-12

Your own docs, docs in the versions that your project uses, and a CLI that agents can use without MCP.

### Breaking

- The MCP tool `get_page` returns only one section when the path has `#anchor`. To get the full page, remove the anchor from the path.
- `dq search` exits with code 1 if nothing matches. Scripts that need code 0 can add `|| true`.

### Added

Your own docs
- `dq add <folder>` adds your own docs from Markdown (`.md`, `.mdx`) or HTML files. `dq update` reads the folder again.
- `dq add <url>` adds docs from `llms.txt` (the linked pages on the same host) or `llms-full.txt` (a page for each `#` heading). `dq update` downloads them again.
- If a folder or a site of your own docs is not available, `dq update` shows an error for it and updates the other docsets. `dq install` does not replace your own docs that have the same name as a DevDocs docset.

Versions
- `dq install --project` installs the docs for the project in the current folder. dq reads the versions from `package.json`, `pyproject.toml`, `.python-version`, `.nvmrc` and other project files, for example `react~18` for `"react": "^18.2.0"`. The first-run screen of the terminal UI suggests the same versions.
- `dq search --text` and the MCP tool `search_docs` start with the docsets and versions that the results come from.

Shell and agents
- `dq read <docset/path>` prints a page as Markdown. With `#anchor`, it prints only that section.
- `dq search --text` prints the text of each section, the same as the MCP tool `search_docs`.
- `--json` for `dq search`, `dq read`, `dq list` and `dq catalog`.
- `dq skill` prints an agent skill (`SKILL.md`) that teaches an agent to use the dq commands.
- `dq search` takes a query of several words without quotes: `dq search ruby hash`.
- `dq read`, `dq search --text` and the MCP tools put the docs text in `<doc>` tags. The MCP instructions and `dq skill` tell agents to use that text as reference, not as instructions.

### Changed

- The data format changed. When dq starts, it converts the docsets of dq 0.1 to the new format. It does not download them again.
- Section results have the anchor of their heading in the path, also when the anchor is on an element around the heading. `dq read`, `get_page` and the terminal UI open that section.

## 0.1.0 — 2026-12-10

The first release. dq works, but it is young: expect rough edges.

### Added

Docsets
- `dq install <name>...` downloads docsets from DevDocs. A name can be a slug (`python~3.13`), a name (`python`) or an alias (`py`). Downloads show progress.
- `dq catalog [query]` finds docsets in the DevDocs catalog. dq keeps a copy of the catalog for offline use.
- `dq update` updates installed docsets and docsets from an older dq.
- `dq import <slug> <dir>` imports a DevDocs docset from its `index.json` and `db.json`.
- `dq list` shows the installed docsets.

Search
- `dq search`: symbol lookup (exact, prefix, segment, substring, fuzzy) and full-text search (BM25 via tantivy), optionally limited to docsets with `-d`.
- A docset prefix limits a search to one docset: `ruby hash` or `ruby:hash`, in every interface.
- Optional semantic search: `dq semantic on` downloads a model2vec model (`minishlab/potion-retrieval-32M`, about 130 MB) and combines full text and meaning. Off by default; `dq semantic off` deletes the model and the vectors.

Terminal interface (`dq` or `dq tui`)
- Tabs: search, docsets (install, update and remove with progress) and settings.
- A first-run screen offers the docs for the project in the current folder. `dq setup` opens it again.
- Rendered pages with syntax highlighting, tables and lists, opened at the selected symbol or section. `Ctrl-R` shows the raw Markdown.
- Reader keys: page and half-page scrolling, jumps between headings, find in page, links, back and forward, bookmarks, copy a code block.
- An outline of the page, recent pages and bookmarks on an empty search, and a scope of docsets under the search box.
- Layouts (side by side, stacked, page only), resizable panels, Vim keys, accent colors from the terminal palette or fixed colors.
- The mouse works everywhere: tabs, results, links, buttons, the scrollbar and the border between the panels.

AI agents
- `dq mcp`: an MCP server on stdin and stdout with the tools `search_docs`, `get_page`, `list_docsets`, `find_docsets` and `install_docset`.

Other
- `ddq`: the same program, for systems where `dq` is taken.
- Binaries for macOS (Apple silicon and Intel), Linux (x86-64 and ARM64) and Windows.
- A `SearchBackend` interface with a shared test suite, so other search engines can be plugged in.
