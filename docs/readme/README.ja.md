<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-ja.webp"><img alt="dq：ドキュメントのための jq" src="../brand/banner-ja-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#ステータス) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · **日本語** · [한국어](README.ko.md)

dq はあなたのコンピューター上でドキュメントを検索します。ネットワーク接続は不要です。あなたと AI ツールのためのツールです。

`push` と入力すると、dq は `Vec::push` を表示します。普段の言葉で質問すると、dq は該当するセクションを表示します。dq は Rust の単一バイナリです。アカウントもテレメトリもありません。検索内容はあなたのコンピューターから出ません。

- **ローカルモデル**：Ollama や LM Studio の小さなモデルが、正しいバージョンの正確なテキストを受け取ります。API を推測する必要はありません。
- **ネットワークなし**：dq は飛行機、電車、隔離されたネットワークで動きます。ドキュメントセットはファイルの集まりです。別のコンピューターにコピーできます。
- **ターミナルユーザー**：dq は [DevDocs](https://devdocs.io) と同じようにシンボルを検索します。ターミナルから離れる必要はありません。

### ステータス

**プレリリース。** アイデアを検証しています。リリースやパッケージはまだありません。コマンドとファイル形式は変わる可能性があります。

現在 dq ができること：

- `index.json` と `db.json` から [DevDocs](https://devdocs.io) のドキュメントセットを取り込む。
- シンボルを検索する：完全一致、前方一致、セグメント、部分一致、あいまい一致。
- ドキュメントの本文を検索する（BM25、[tantivy](https://github.com/quickwit-oss/tantivy)）。

`ddq` コマンドは `dq` と同じプログラムです。システムに別の `dq` コマンドがある場合は `ddq` を使ってください。

### ソースからインストール

最新の安定版 Rust が必要です。

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

このコマンドは `dq` と `ddq` を `~/.cargo/bin` にインストールします。

### はじめに

1. DevDocs のドキュメントセットの `index.json` と `db.json` をフォルダー（例：`./rust`）にダウンロードします。ファイルは `https://documents.devdocs.io/rust/index.json` と `https://documents.devdocs.io/rust/db.json` にあります。
2. ドキュメントセットを取り込みます：

   ```bash
   dq import rust ./rust
   ```

3. 検索します：

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. インストール済みのドキュメントセットを表示します：

   ```bash
   dq list
   ```

dq はデータを `~/.local/share/dq` に保存します。別のフォルダーを使うには `--data` または `DQ_DATA` を指定します。すべてのコマンド：`dq --help`。

### 構成

| クレート | 役割 |
|---|---|
| `dq-core` | ドキュメントセット、エントリ、ページ、チャンク。チャンク ID はテキストのハッシュです。 |
| `dq-ingest-devdocs` | DevDocs の JSON を読み、ページを Markdown に変換し、セクションに分けます。 |
| `dq-search` | `SearchBackend` インターフェース、シンボル検索、ランク融合、すべてのバックエンドが通るべきテスト。 |
| `dq-search-tantivy` | 組み込みの全文検索バックエンド。 |
| `dq-cli` | `dq` と `ddq` コマンド。 |

ドキュメントセットのパックには、検索エンジンのインデックスではなくドキュメントそのものが入っています。そのため、バックエンドを替えて同じパックから新しいインデックスを作れます。

**ドキュメントのライセンス。** 各ドキュメントセットには、作者と DevDocs によるライセンスと帰属表示があります。`dq` 自体は [MIT](../../LICENSE) ライセンスです。

気に入ったら [Star を](https://github.com/mikekosulin/dq) · アイデアやバグは [issue へ](https://github.com/mikekosulin/dq/issues/new/choose) · 脆弱性は [非公開で報告](../../SECURITY.md)

[変更履歴](../../CHANGELOG.md) · [コントリビュート](../../CONTRIBUTING.md) · [AI ポリシー](../../AI_POLICY.md) · [MIT](../../LICENSE)
