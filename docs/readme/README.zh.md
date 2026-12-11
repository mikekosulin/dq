<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-zh.webp"><img alt="dq：文档界的 jq" src="../brand/banner-zh-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · **中文** · [日本語](README.ja.md) · [한국어](README.ko.md)

**dq 是一款离线文档搜索工具，既能在终端里用，也能给你的 AI 智能体用。**

从 [DevDocs](https://devdocs.io) 下载一次 Rust、Python、React 或其他约 860 个文档集（docset）中任意一个的文档。之后，dq 直接在你的电脑上搜索，无需联网。你可以在终端界面（TUI）或 shell 中查看结果，也可以让智能体通过 MCP 读取。

单个 Rust 二进制文件。MIT 许可证。无需账号，没有遥测。

<img alt="dq 终端界面：左侧是结果，右侧是页面" src="../screenshots/tui.webp">

## 适合谁用

- **你在用本地模型写代码**（Ollama、LM Studio）。小模型会编造 API。有了 dq，模型会去查你所安装版本的真实文档，而且不需要联网。
- **你会向智能体询问文档相关的问题**。把 dq 接入 Claude Code、Cursor 或其他 MCP 客户端。智能体会去读文档，而不是靠猜。
- **你习惯在终端里看文档**。dq 类似 Dash、Zeal 或 DevDocs，但不用离开终端。不需要智能体。
- **你在没有网络的环境下工作**：在飞机上、火车上，或在物理隔离（air-gapped）的环境中。

## 快速上手

在 macOS 或 Linux 上用 [Homebrew](https://brew.sh) 安装：

```bash
brew install mikekosulin/tap/dq
```

也可以从 [Releases](https://github.com/mikekosulin/dq/releases) 下载适用于 macOS、Linux 或 Windows 的二进制文件，或者用最新的稳定版 [Rust](https://rustup.rs) 从源码构建：

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

这会安装两个命令：`dq` 和 `ddq`。它们是同一个程序。如果系统里已经有另一个 `dq`，就用 `ddq`。

安装一些文档，然后开始搜索：

```bash
dq install rust python   # 从 DevDocs 下载（只需联网一次）
dq                       # 打开终端界面
```

输入 `push`。就这么简单。

## 你自己的文档

添加一个包含 Markdown（`.md`、`.mdx`）或 HTML 文件的文件夹。例如，你项目的文档，或 DevDocs 没有收录的库的文档：

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq 会跳过隐藏文件夹、`node_modules` 和 `target`。如果不指定 `--name`，文档集会使用文件夹的名称。`dq update` 会重新读取该文件夹。在终端界面、shell 和 MCP 中，你的文档和其他文档集用法相同。

很多文档网站会发布 [`llms.txt`](https://llmstxt.org)。用它的 URL 添加：

```bash
dq add https://docs.astral.sh/uv/llms.txt     # 下载 llms.txt 链接到的页面
dq add https://example.com/llms-full.txt      # 单个文件：每个 `#` 标题生成一个页面
```

dq 只下载与 `llms.txt` 在同一主机上的链接。下载后，这些文档无需联网即可使用。`dq update` 会重新下载它们。

## 在终端中使用

不带参数运行 `dq` 会打开终端界面。首次启动时，它会推荐当前文件夹中项目所需的文档；`dq setup` 可以再次打开这个界面。界面有三个标签页：**search**、**docsets**（安装、更新、删除，并显示进度）和 **settings**（布局、目录、颜色、鼠标、Vim 按键、语义搜索）。

| 按键 | 作用 |
|---|---|
| 输入 | 边输入边搜索 |
| `↑` `↓` | 选择结果 |
| `Enter` | 阅读页面（`Tab` 回到搜索框） |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | 输入时滚动页面 |
| `Esc` | 离开搜索框：之后 `1` `2` `3` 切换标签页。再按 `Esc` 打开菜单 |
| `Ctrl-O` | 下一个标签页 |
| `?` | 全部按键 |

在页面中：`Space` 和 `b` 翻一屏，`]` 和 `[` 在标题间跳转，`/` 查找文字，`f` 选择链接，`y` 复制代码块，`m` 添加书签，`H` 和 `L` 后退和前进。也可以用鼠标：点击标签页、结果、链接和代码块上的 `⧉ copy` 按钮，还可以拖动面板之间的边框。

只想在一个文档集中搜索时，把它的名字放在最前面：`ruby hash` 或 `ruby:hash`。在 `dq search` 和 MCP 中用法相同。

## 在 shell 中使用

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

符号搜索支持精确名称、前缀、路径片段、子串和模糊匹配。全文搜索使用 BM25（[tantivy](https://github.com/quickwit-oss/tantivy)）对章节排序。

阅读一个结果。带 `#anchor` 的路径只输出该章节。不带 `#anchor` 的路径输出完整页面：

```bash
dq read rust/std/vec/struct.vec#method.push
```

给 `dq search` 加上 `--text`，它会以 Markdown 格式输出每个章节的文本。这与 MCP 返回的输出相同。如果没有匹配结果，`dq search` 以退出码 1 退出。智能体和脚本可以不通过 MCP，直接使用 `dq search --text` 和 `dq read`。

给 `search`、`read`、`list` 或 `catalog` 加上 `--json`，可以得到 JSON 输出：

```bash
dq search push --json | jq -r '.symbols[].path'
```

管理文档集：

```bash
dq catalog react      # 在 DevDocs 目录中查找文档集
dq install react~18   # 安装指定版本
dq install --project  # 安装当前文件夹中项目所需的文档，版本与项目一致
dq list               # 列出已安装的文档集
dq update             # 更新已过期的文档集
dq add ./docs         # 从文件夹或 llms.txt URL 添加你自己的文档
```

运行 `dq --help` 查看所有命令。

## 配合 AI 智能体使用（CLI）

能使用 shell 的智能体可以直接使用 dq。`dq skill` 会输出一个智能体技能（skill），教智能体使用 dq 的命令。为 Claude Code 安装它：

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

其他智能体请把同一个文件放到该智能体读取技能的位置，或者把它添加到 `AGENTS.md` 中。

## 配合 AI 智能体使用（MCP）

`dq mcp` 会通过 stdio 启动一个 MCP 服务器。添加到 Claude Code：

```bash
claude mcp add dq -- dq mcp
```

其他 MCP 客户端（Cursor、LM Studio 等）请使用以下配置：

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

智能体可以使用这些工具：

| 工具 | 作用 |
|---|---|
| `search_docs` | 查找符号和章节。返回每个章节的文本。 |
| `get_page` | 以 Markdown 格式返回一个章节。如果路径不带 `#anchor`，则返回完整页面。 |
| `list_docsets` | 列出已安装的文档集。 |
| `find_docsets` | 在 DevDocs 目录中查找文档集。 |
| `install_docset` | 从 DevDocs 安装文档集。 |

搜索、页面和文档集列表都可以离线使用。只有 `find_docsets` 和 `install_docset` 可能需要联网。

## 语义搜索（可选）

语义搜索按含义查找章节，而不只是按字词匹配。默认关闭。

```bash
dq semantic on    # 下载模型（约 130 MB）并生成向量
dq semantic       # 查看状态
dq semantic off   # 关闭并删除模型和向量
```

dq 使用 [model2vec](https://github.com/MinishLab/model2vec) 和 `minishlab/potion-retrieval-32M` 模型（MIT）。模型在 CPU 上运行，下载后无需网络。dq 用 reciprocal rank fusion 合并全文搜索和语义搜索的结果。符号搜索不受影响。TUI、`dq search` 和 MCP 使用同一套搜索。

## dq 与同类工具

- **[DevDocs](https://devdocs.io)** 是 dq 的文档来源。如果你想在浏览器标签页里看文档，用 DevDocs。如果你想在终端或智能体里用，用 dq。
- **[Zeal](https://zealdocs.org) 和 [Dash](https://kapeli.com/dash)** 是离线文档的桌面应用。如果你更喜欢图形界面，就用它们。dq 是终端工具，使用的是 DevDocs 文档集，而不是 Dash 文档集。
- **[Context7](https://context7.com)** 是托管的 MCP 服务。它有很多 DevDocs 没有收录的库的文档，但需要联网。dq 在你的电脑上运行，可以离线使用，但内容仅限于 DevDocs 已有的文档。

## 状态

**早期版本（0.1）**。dq 已经可以使用，但还很年轻。命令和文件格式可能会在版本之间发生变化。详见[更新日志](../../CHANGELOG.md)。

dq 的数据存放在 `~/.local/share/dq`。如需使用其他目录，请设置 `--data` 或 `DQ_DATA`。

## 许可证

dq 采用 [MIT](../../LICENSE) 许可证。文档来自 [DevDocs](https://devdocs.io)。每个文档集保留各自的许可证和署名。

[提交 issue](https://github.com/mikekosulin/dq/issues/new/choose) · [报告漏洞](../../SECURITY.md) · [参与贡献](../../CONTRIBUTING.md) · [AI 政策](../../AI_POLICY.md)
