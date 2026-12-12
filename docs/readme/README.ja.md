<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-ja.webp"><img alt="dq：ドキュメントのための jq" src="../brand/banner-ja-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · **日本語** · [한국어](README.ko.md)

**dq は、ターミナルと AI エージェントのためのオフラインドキュメント検索ツールです。**

Rust、Python、React など、[DevDocs](https://devdocs.io) にある約 860 のドキュメントセット（docset）から、必要なものを一度だけダウンロードします。その後は dq が手元のマシン上で、ネットワークなしで検索します。結果はターミナル UI（TUI）やシェルで読めるほか、AI エージェントが MCP 経由で読むこともできます。

Rust 製のシングルバイナリ。MIT ライセンス。アカウント不要、テレメトリなし。

<img alt="dq のターミナル UI：左に結果、右にページ" src="../screenshots/tui.webp">

## こんな人におすすめ

- **ローカルモデルでコードを書いている**（Ollama、LM Studio）。小さなモデルは存在しない API をでっち上げます。dq を使えば、モデルはインストールしたバージョンの本物のドキュメントを参照します。インターネットも不要です。
- **エージェントにドキュメントについて質問している**。dq を Claude Code、Cursor などの MCP クライアントに接続しましょう。エージェントは推測せずに、ドキュメントを読みます。
- **ターミナルでドキュメントを読んでいる**。dq は Dash、Zeal、DevDocs のようなツールですが、ターミナルから離れる必要はありません。エージェントも不要です。
- **ネットワークのない環境で作業している**：飛行機や電車の中、エアギャップ環境など。

## クイックスタート

macOS または Linux では [Homebrew](https://brew.sh) で：

```bash
brew install mikekosulin/tap/dq
```

または [Releases](https://github.com/mikekosulin/dq/releases) から macOS、Linux、Windows 用のバイナリをダウンロードするか、最新の安定版 [Rust](https://rustup.rs) でソースからビルドしてください。

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

これで `dq` と `ddq` の 2 つのコマンドがインストールされます。どちらも同じプログラムです。システムに別の `dq` がすでにある場合は `ddq` を使ってください。

ドキュメントをインストールして、検索を始めましょう。

```bash
dq install rust python   # DevDocs からダウンロード（ネットワークが必要なのは一度だけ）
dq                       # TUI を開く
```

`push` と入力してみてください。それだけです。

## 自分のドキュメント

Markdown（`.md`、`.mdx`）または HTML のファイルがあるフォルダーを追加できます。たとえば、自分のプロジェクトのドキュメントや、DevDocs にないライブラリのドキュメントです。

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq は隠しフォルダー、`node_modules`、`target` をスキップします。`--name` を指定しないと、ドキュメントセットの名前はフォルダー名になります。`dq update` はフォルダーをもう一度読み込みます。自分のドキュメントは、ターミナル UI、シェル、MCP で、他のドキュメントセットと同じように使えます。

多くのドキュメントサイトは [`llms.txt`](https://llmstxt.org) を公開しています。URL で追加できます。

```bash
dq add https://docs.astral.sh/uv/llms.txt     # llms.txt がリンクしているページをダウンロード
dq add https://example.com/llms-full.txt      # 1 つのファイル：`#` 見出しごとに 1 ページ
```

dq は `llms.txt` と同じホストにあるリンクだけをダウンロードします。ダウンロード後は、ネットワークなしでドキュメントを使えます。`dq update` はドキュメントをもう一度ダウンロードします。

## ターミナルで使う

引数なしで `dq` を実行すると、ターミナル UI が開きます。初回起動時には、現在のフォルダーのプロジェクトに合うドキュメントを提案します。`dq setup` でこの画面をもう一度開けます。タブは 3 つです：**search**、**docsets**（進捗付きでインストール・更新・削除）、**settings**（レイアウト、目次、色、マウス、Vim キー、セマンティック検索）。

| キー | 動作 |
|---|---|
| 入力 | 入力しながら検索 |
| `↑` `↓` | 結果を選ぶ |
| `Enter` | ページを読む（`Tab` で検索ボックスに戻る） |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | 入力したままページをスクロール |
| `Esc` | 検索ボックスを離れる：その後 `1` `2` `3` でタブを切り替え。もう一度 `Esc` でメニュー |
| `Ctrl-O` | 次のタブ |
| `?` | すべてのキー |

ページでは、`Space` と `b` で 1 画面ずつ移動、`]` と `[` で見出し間を移動、`/` でテキスト検索、`f` でリンクを選択、`y` でコードブロックをコピー、`m` でブックマーク、`H` と `L` で戻る・進む。マウスも使えます：タブ、結果、リンク、コードブロックの `⧉ copy` ボタンをクリックでき、パネルの境界はドラッグできます。

1 つのドキュメントセットだけを検索するには、名前を先頭に書きます：`ruby hash` または `ruby:hash`。`dq search` と MCP でも同じです。

## シェルから使う

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

シンボル検索は、完全一致、前方一致、パスの一部、部分文字列、あいまい一致で探します。全文検索は BM25（[tantivy](https://github.com/quickwit-oss/tantivy)）でセクションをランク付けします。

結果を読むには `dq read` を使います。パスに `#anchor` があれば、そのセクションだけを出力します。なければ、ページ全体を出力します。

```bash
dq read rust/std/vec/struct.vec#method.push
```

`dq search` に `--text` を付けると、各セクションのテキストを Markdown で出力します。これは MCP と同じ出力です。一致するものがない場合、`dq search` は終了コード 1 で終了します。エージェントやスクリプトは、MCP なしで `dq search --text` と `dq read` を使えます。

`search`、`read`、`list`、`catalog` に `--json` を付けると、JSON で出力します。

```bash
dq search push --json | jq -r '.symbols[].path'
```

ドキュメントセットの管理：

```bash
dq catalog react      # DevDocs のカタログからドキュメントセットを探す
dq install react~18   # 特定のバージョンをインストール
dq install --project  # このフォルダーのプロジェクトが使うバージョンのドキュメントをインストール
dq list               # インストール済みのドキュメントセットを表示
dq update             # 古くなったドキュメントセットを更新
dq add ./docs         # フォルダーまたは llms.txt の URL から自分のドキュメントを追加
```

すべてのコマンドは `dq --help` で確認できます。

## AI エージェントと使う（CLI）

シェルを使えるエージェントは、dq を直接使えます。`dq skill` は、エージェントにコマンドを教えるエージェントスキルを出力します。Claude Code にインストールするには：

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

その他のエージェントでは、同じファイルをエージェントがスキルを読み込む場所に置くか、`AGENTS.md` に追加してください。

## AI エージェントと使う（MCP）

`dq mcp` は stdio で MCP サーバーを起動します。Claude Code に追加するには：

```bash
claude mcp add dq -- dq mcp
```

その他の MCP クライアント（Cursor、LM Studio など）では、次の設定を使います。

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

エージェントは次のツールを使えます。

| ツール | 機能 |
|---|---|
| `search_docs` | シンボルとセクションを探します。各セクションのテキストを返します。 |
| `get_page` | 1 つのセクションを Markdown で返します。パスに `#anchor` がない場合は、ページ全体を返します。 |
| `list_docsets` | インストール済みのドキュメントセットを一覧表示します。 |
| `find_docsets` | DevDocs のカタログからドキュメントセットを探します。 |
| `install_docset` | DevDocs からドキュメントセットをインストールします。 |

検索、ページ、ドキュメントセット一覧はオフラインで動作します。ネットワークが必要になりうるのは `find_docsets` と `install_docset` だけです。

## セマンティック検索（オプション）

セマンティック検索は、単語だけでなく意味でセクションを探します。デフォルトではオフです。

```bash
dq semantic on    # モデル（約 130 MB）をダウンロードしてベクトルを作成
dq semantic       # 状態を表示
dq semantic off   # オフにしてモデルとベクトルを削除
```

dq は [model2vec](https://github.com/MinishLab/model2vec) と `minishlab/potion-retrieval-32M` モデル（MIT）を使います。モデルは CPU で動き、ダウンロード後はネットワーク不要です。全文検索とセマンティック検索の結果は reciprocal rank fusion で統合します。シンボル検索は変わりません。TUI、`dq search`、MCP はすべて同じ検索を使います。

## dq と類似ツール

- **[DevDocs](https://devdocs.io)** は dq のドキュメントの提供元です。ブラウザのタブでドキュメントを読みたいなら DevDocs を使ってください。ターミナルやエージェントで使いたいなら dq を使ってください。
- **[Zeal](https://zealdocs.org) と [Dash](https://kapeli.com/dash)** はオフラインドキュメント用のデスクトップアプリです。GUI が好みならこちらを使ってください。dq はターミナル用のツールで、Dash のドキュメントセットではなく DevDocs のドキュメントセットを使います。
- **[Context7](https://context7.com)** はホスト型の MCP サービスです。DevDocs にない多くのライブラリのドキュメントがありますが、ネットワークが必要です。dq は手元のマシンで動き、オフラインで使えますが、DevDocs にあるものしかありません。

## ステータス

**初期バージョン（0.2）**。dq は動作しますが、まだ若いプロジェクトです。コマンドやファイル形式はバージョン間で変わる可能性があります。[変更履歴](../../CHANGELOG.md)を参照してください。

dq はデータを `~/.local/share/dq` に保存します。別のディレクトリを使うには、`--data` または `DQ_DATA` を指定します。

## ライセンス

dq は [MIT](../../LICENSE) ライセンスです。ドキュメントは [DevDocs](https://devdocs.io) から取得しています。各ドキュメントセットには、それぞれ独自のライセンスと帰属表示があります。

[Issue を作成](https://github.com/mikekosulin/dq/issues/new/choose) · [脆弱性を報告](../../SECURITY.md) · [コントリビュート](../../CONTRIBUTING.md) · [AI ポリシー](../../AI_POLICY.md)
