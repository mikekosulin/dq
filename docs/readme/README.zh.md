<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-zh.webp"><img alt="dq：文档界的 jq" src="../brand/banner-zh-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#状态) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · **中文** · [日本語](README.ja.md) · [한국어](README.ko.md)

dq 在你的电脑上查找文档。它不需要网络连接。它为你和你的 AI 工具服务。

输入 `push`，dq 显示 `Vec::push`。用自然语言提问，dq 显示正确的章节。dq 是一个 Rust 二进制文件。它没有账号，也没有遥测。你的查询留在你的电脑上。

- **本地模型**：Ollama 或 LM Studio 中的小模型得到正确版本的准确文本，不必猜测 API。
- **无网络**：dq 可在飞机上、火车上和隔离网络中使用。文档集就是一组文件，可以复制到另一台电脑。
- **终端用户**：dq 像 [DevDocs](https://devdocs.io) 一样查找符号，无需离开终端。

### 状态

**预发布。** 我们正在验证这个想法。目前没有正式版本和安装包。命令和文件格式可能会变化。

dq 现在可以：

- 从 `index.json` 和 `db.json` 文件导入 [DevDocs](https://devdocs.io) 文档集。
- 查找符号：精确匹配、前缀、分段、子串和模糊匹配。
- 在文档中查找文本（BM25，[tantivy](https://github.com/quickwit-oss/tantivy)）。

`ddq` 命令与 `dq` 是同一个程序。如果系统中已有另一个 `dq` 命令，请使用 `ddq`。

### 从源码安装

需要最新的稳定版 Rust。

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

此命令把 `dq` 和 `ddq` 安装到 `~/.cargo/bin`。

### 开始使用

1. 把 DevDocs 文档集的 `index.json` 和 `db.json` 下载到一个目录，例如 `./rust`。文件地址是 `https://documents.devdocs.io/rust/index.json` 和 `https://documents.devdocs.io/rust/db.json`。
2. 导入文档集：

   ```bash
   dq import rust ./rust
   ```

3. 搜索：

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. 显示已安装的文档集：

   ```bash
   dq list
   ```

dq 把数据保存在 `~/.local/share/dq`。要使用其他目录，请设置 `--data` 或 `DQ_DATA`。查看所有命令：`dq --help`。

### 结构

| Crate | 作用 |
|---|---|
| `dq-core` | 文档集、条目、页面和片段。片段 ID 是其文本的哈希。 |
| `dq-ingest-devdocs` | 读取 DevDocs JSON，把页面转换为 Markdown，并把页面分成章节。 |
| `dq-search` | `SearchBackend` 接口、符号查找、排名融合，以及每个后端必须通过的测试。 |
| `dq-search-tantivy` | 内置全文搜索后端。 |
| `dq-cli` | `dq` 和 `ddq` 命令。 |

文档集包保存的是文档本身，而不是搜索引擎的索引。因此可以更换后端，并用同一个包建立新索引。

**文档许可。** 每个文档集都有其作者和 DevDocs 提供的许可与署名。`dq` 本身采用 [MIT](../../LICENSE) 许可。

喜欢 dq？[点个 Star](https://github.com/mikekosulin/dq) · 有想法或发现 bug？[提交 issue](https://github.com/mikekosulin/dq/issues/new/choose) · 发现安全漏洞？[私下报告](../../SECURITY.md)

[更新日志](../../CHANGELOG.md) · [参与贡献](../../CONTRIBUTING.md) · [AI 政策](../../AI_POLICY.md) · [MIT](../../LICENSE)
