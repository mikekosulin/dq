<h1><picture><source media="(prefers-color-scheme: dark)" srcset="docs/brand/banner-en.webp"><img alt="dq: like jq, but for docs" src="docs/brand/banner-en-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**English** · [Español](docs/readme/README.es.md) · [Français](docs/readme/README.fr.md) · [Português](docs/readme/README.pt.md) · [Русский](docs/readme/README.ru.md) · [中文](docs/readme/README.zh.md) · [日本語](docs/readme/README.ja.md) · [한국어](docs/readme/README.ko.md)

**dq is offline documentation search for your terminal and your AI agent.**

Download the docs for Rust, Python, React or any of the ~860 docsets from [DevDocs](https://devdocs.io) once. After that, dq searches them on your computer, without a network. You read the result in a terminal UI, in the shell, or your agent reads it through MCP.

One Rust binary. MIT license. No account, no telemetry.

<img alt="dq terminal UI: results on the left, the page on the right" src="docs/screenshots/tui.webp">

## Who it is for

- **You code with a local model** (Ollama, LM Studio). Small models invent APIs. With dq, the model looks up the real docs for the version you installed, and it does not need the internet.
- **You ask your agent about docs.** Connect dq to Claude Code, Cursor or another MCP client. The agent reads the docs instead of guessing.
- **You read docs in the terminal.** dq is like Dash, Zeal or DevDocs, but you do not leave the terminal. No agent needed.
- **You work without a network:** on a plane, on a train, or in an air-gapped environment.

## Quick start

With [Homebrew](https://brew.sh) on macOS or Linux:

```bash
brew install mikekosulin/tap/dq
```

Or download a binary for macOS, Linux or Windows from [Releases](https://github.com/mikekosulin/dq/releases), or build dq from source with the latest stable [Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

This installs two commands: `dq` and `ddq`. They are the same program. Use `ddq` if your system already has a different `dq`.

Install some docs and start searching:

```bash
dq install rust python   # download from DevDocs (needs a network once)
dq                       # open the terminal UI
```

Type `push`. That is all.

## Your own docs

Add a folder with Markdown (`.md`, `.mdx`) or HTML files. For example, the docs of your project or of a library that DevDocs does not have:

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq skips hidden folders, `node_modules` and `target`. The docset gets the name of the folder if you do not give `--name`. `dq update` reads the folder again. Your docs work like other docsets in the terminal UI, the shell and MCP.

Many docs sites publish [`llms.txt`](https://llmstxt.org). Add one by its URL:

```bash
dq add https://docs.astral.sh/uv/llms.txt     # downloads the pages that llms.txt links to
dq add https://example.com/llms-full.txt      # one file: a page for each `#` heading
```

dq downloads only the links on the same host as `llms.txt`. After the download, the docs work without a network. `dq update` downloads them again.

## In the terminal

`dq` with no arguments opens the terminal UI. On the first start it offers the docs for the project in the current folder; `dq setup` shows that screen again. The UI has three tabs: **search**, **docsets** (install, update, remove, with progress) and **settings** (layout, outline, colors, mouse, Vim keys, semantic search).

| Key | Action |
|---|---|
| type | Search as you type |
| `↑` `↓` | Select a result |
| `Enter` | Read the page (`Tab` goes back to the search box) |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | Scroll the page while you type |
| `Esc` | Leave the search box: then `1` `2` `3` switch tabs. `Esc` again opens the menu |
| `Ctrl-O` | Next tab |
| `?` | All keys |

On the page: `Space` and `b` scroll a screen, `]` and `[` jump between headings, `/` finds text, `f` selects links, `y` copies a code block, `m` adds a bookmark, `H` and `L` go back and forward. The mouse works too: click tabs, results, links, the `⧉ copy` button on code blocks, and drag the border between the panels.

To search one docset, put its name first: `ruby hash` or `ruby:hash`. This works the same way in `dq search` and in MCP.

## From the shell

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

Symbol search finds exact names, prefixes, path segments, substrings and fuzzy matches. Full-text search ranks sections with BM25 ([tantivy](https://github.com/quickwit-oss/tantivy)).

Read a result. A path with `#anchor` prints only that section. A path without it prints the full page:

```bash
dq read rust/std/vec/struct.vec#method.push
```

Add `--text` to `dq search` to print the text of each section as Markdown. This is the same output that MCP gives. If nothing matches, `dq search` exits with code 1. Agents and scripts can use `dq search --text` and `dq read` without MCP.

Add `--json` to `search`, `read`, `list` or `catalog` to get JSON:

```bash
dq search push --json | jq -r '.symbols[].path'
```

Manage your docsets:

```bash
dq catalog react      # find docsets in the DevDocs catalog
dq install react~18   # install a specific version
dq install --project  # install the docs for the project in this folder, in the versions it uses
dq list               # show installed docsets
dq update             # update docsets that are out of date
dq add ./docs         # add your own docs from a folder or an llms.txt URL
```

Run `dq --help` for all commands.

## With your AI agent (CLI)

An agent with a shell can use dq directly. `dq skill` prints an agent skill that teaches the agent the commands. Install it for Claude Code:

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

For other agents, put the same file where the agent reads skills, or add it to `AGENTS.md`.

## With your AI agent (MCP)

`dq mcp` starts an MCP server on stdio. Add it to Claude Code:

```bash
claude mcp add dq -- dq mcp
```

For other MCP clients (Cursor, LM Studio and others), use this configuration:

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

The agent gets these tools:

| Tool | What it does |
|---|---|
| `search_docs` | Finds symbols and sections. Returns the text of each section. |
| `get_page` | Returns one section as Markdown, or the full page if the path has no `#anchor`. |
| `list_docsets` | Lists the installed docsets. |
| `find_docsets` | Finds docsets in the DevDocs catalog. |
| `install_docset` | Installs a docset from DevDocs. |

Search, pages and the docset list work offline. Only `find_docsets` and `install_docset` can need the network.

## Semantic search (optional)

Semantic search finds sections by meaning, not only by words. It is off by default.

```bash
dq semantic on    # download the model (~130 MB) and build vectors
dq semantic       # show the state
dq semantic off   # turn it off, delete the model and the vectors
```

dq uses [model2vec](https://github.com/MinishLab/model2vec) with the `minishlab/potion-retrieval-32M` model (MIT). The model runs on the CPU. After the download, it needs no network. dq combines the full-text results and the semantic results with reciprocal rank fusion. Symbol search does not change. The terminal UI, `dq search` and MCP all use the same search.

## dq and similar tools

- **[DevDocs](https://devdocs.io)** is where dq gets its docs. Use DevDocs if you want the docs in a browser tab. Use dq if you want them in the terminal or in your agent.
- **[Zeal](https://zealdocs.org) and [Dash](https://kapeli.com/dash)** are desktop apps for offline docs. Use them if you prefer a GUI. dq is a terminal tool, and it uses DevDocs docsets, not Dash docsets.
- **[Context7](https://context7.com)** is a hosted MCP service. It has docs for many libraries that DevDocs does not have, but it needs a network. dq runs on your computer, works offline, and has only what DevDocs has.

## Status

**Early version (0.1).** dq works, but it is young. Commands and file formats can change between versions. See the [changelog](CHANGELOG.md).

dq keeps its data in `~/.local/share/dq`. To use a different directory, set `--data` or `DQ_DATA`.

## License

dq is [MIT](LICENSE). The docs come from [DevDocs](https://devdocs.io). Each docset keeps its own license and attribution.

[Open an issue](https://github.com/mikekosulin/dq/issues/new/choose) · [Report a vulnerability](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [AI policy](AI_POLICY.md)
