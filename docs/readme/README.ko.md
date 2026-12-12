<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-ko.webp"><img alt="dq: 문서를 위한 jq" src="../brand/banner-ko-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · **한국어**

**dq는 터미널과 AI 에이전트를 위한 오프라인 문서 검색 도구입니다.**

Rust, Python, React 등 [DevDocs](https://devdocs.io)의 약 860개 문서 세트(docset) 중 필요한 문서를 한 번만 내려받으세요. 그다음부터 dq는 네트워크 없이 내 컴퓨터에서 검색합니다. 결과는 터미널 UI(TUI)나 셸에서 읽을 수 있고, 에이전트는 MCP로 읽습니다.

Rust 바이너리 하나. MIT 라이선스. 계정도, 텔레메트리도 없습니다.

<img alt="dq 터미널 UI: 왼쪽에 결과, 오른쪽에 페이지" src="../screenshots/tui.webp">

## 누구를 위한 도구인가요

- **로컬 모델로 코딩합니다** (Ollama, LM Studio). 작은 모델은 API를 지어냅니다. dq를 쓰면 모델이 설치된 버전의 실제 문서를 찾아보고, 인터넷도 필요 없습니다.
- **에이전트에게 문서에 관해 묻습니다.** dq를 Claude Code, Cursor 또는 다른 MCP 클라이언트에 연결하세요. 에이전트가 추측하는 대신 문서를 읽습니다.
- **터미널에서 문서를 읽습니다.** dq는 Dash, Zeal, DevDocs와 비슷하지만 터미널을 떠날 필요가 없습니다. 에이전트가 없어도 됩니다.
- **네트워크 없이 작업합니다:** 비행기나 기차 안, 또는 망분리(에어갭) 환경에서도요.

## 빠른 시작

macOS나 Linux에서는 [Homebrew](https://brew.sh)로:

```bash
brew install mikekosulin/tap/dq
```

또는 [Releases](https://github.com/mikekosulin/dq/releases)에서 macOS, Linux, Windows용 바이너리를 내려받거나, 최신 안정 버전 [Rust](https://rustup.rs)로 소스에서 빌드하세요.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

그러면 `dq`와 `ddq` 두 명령이 설치됩니다. 둘은 같은 프로그램입니다. 시스템에 다른 `dq`가 이미 있다면 `ddq`를 쓰세요.

문서를 설치하고 검색을 시작하세요.

```bash
dq install rust python   # DevDocs에서 내려받기 (네트워크는 한 번만 필요)
dq                       # 터미널 UI 열기
```

`push`를 입력하세요. 그게 전부입니다.

## 내 문서

Markdown(`.md`, `.mdx`)이나 HTML 파일이 있는 폴더를 추가하세요. 예를 들어 내 프로젝트의 문서나 DevDocs에 없는 라이브러리의 문서를 추가할 수 있습니다.

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq는 숨김 폴더, `node_modules`, `target`을 건너뜁니다. `--name`을 지정하지 않으면 문서 세트 이름은 폴더 이름이 됩니다. `dq update`는 폴더를 다시 읽습니다. 내 문서는 터미널 UI, 셸, MCP에서 다른 문서 세트와 똑같이 동작합니다.

많은 문서 사이트가 [`llms.txt`](https://llmstxt.org)를 공개합니다. URL로 추가하세요.

```bash
dq add https://docs.astral.sh/uv/llms.txt     # llms.txt가 링크하는 페이지 내려받기
dq add https://example.com/llms-full.txt      # 파일 하나: `#` 제목마다 페이지 하나
```

dq는 `llms.txt`와 같은 호스트에 있는 링크만 내려받습니다. 내려받은 뒤에는 네트워크 없이 문서를 쓸 수 있습니다. `dq update`는 문서를 다시 내려받습니다.

## 터미널에서

인수 없이 `dq`를 실행하면 터미널 UI가 열립니다. 처음 실행하면 현재 폴더의 프로젝트에 맞는 문서를 추천합니다. `dq setup`으로 이 화면을 다시 열 수 있습니다. 탭은 세 개입니다: **search**, **docsets**(진행 상황과 함께 설치·업데이트·삭제), **settings**(레이아웃, 목차, 색, 마우스, Vim 키, 시맨틱 검색).

| 키 | 동작 |
|---|---|
| 입력 | 입력하는 대로 검색 |
| `↑` `↓` | 결과 선택 |
| `Enter` | 페이지 읽기 (`Tab`은 검색창으로 돌아감) |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | 입력하면서 페이지 스크롤 |
| `Esc` | 검색창에서 나가기: 그다음 `1` `2` `3`으로 탭 전환. `Esc`를 한 번 더 누르면 메뉴 |
| `Ctrl-O` | 다음 탭 |
| `?` | 모든 키 |

페이지에서는 `Space`와 `b`로 한 화면씩 이동, `]`와 `[`로 제목 사이를 이동, `/`로 텍스트 찾기, `f`로 링크 선택, `y`로 코드 블록 복사, `m`으로 북마크, `H`와 `L`로 뒤로·앞으로 이동합니다. 마우스도 됩니다: 탭, 결과, 링크, 코드 블록의 `⧉ copy` 버튼을 클릭할 수 있고 패널 사이 경계를 끌 수 있습니다.

하나의 문서 세트에서만 찾으려면 이름을 맨 앞에 쓰세요: `ruby hash` 또는 `ruby:hash`. `dq search`와 MCP에서도 똑같이 동작합니다.

## 셸에서

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

심볼 검색은 정확한 이름, 접두사, 경로 세그먼트, 부분 문자열, 퍼지 매칭으로 찾습니다. 전문 검색은 BM25([tantivy](https://github.com/quickwit-oss/tantivy))로 섹션 순위를 매깁니다.

결과를 읽으세요. 경로에 `#anchor`가 있으면 그 섹션만 출력합니다. 없으면 페이지 전체를 출력합니다.

```bash
dq read rust/std/vec/struct.vec#method.push
```

`dq search`에 `--text`를 붙이면 각 섹션의 텍스트를 Markdown으로 출력합니다. 이 출력은 MCP의 출력과 같습니다. 일치하는 결과가 없으면 `dq search`는 종료 코드 1로 끝납니다. 에이전트와 스크립트는 MCP 없이 `dq search --text`와 `dq read`를 쓸 수 있습니다.

`search`, `read`, `list`, `catalog`에 `--json`을 붙이면 JSON으로 출력합니다.

```bash
dq search push --json | jq -r '.symbols[].path'
```

문서 세트 관리:

```bash
dq catalog react      # DevDocs 카탈로그에서 문서 세트 찾기
dq install react~18   # 특정 버전 설치
dq install --project  # 이 폴더의 프로젝트가 쓰는 버전의 문서 설치
dq list               # 설치된 문서 세트 보기
dq update             # 오래된 문서 세트 업데이트
dq add ./docs         # 폴더나 llms.txt URL에서 내 문서 추가
```

모든 명령은 `dq --help`로 확인하세요.

## AI 에이전트와 함께 (CLI)

셸을 쓸 수 있는 에이전트는 dq를 바로 사용할 수 있습니다. `dq skill`은 에이전트에게 명령을 알려 주는 에이전트 스킬을 출력합니다. Claude Code에 설치하려면:

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

다른 에이전트에서는 같은 파일을 에이전트가 스킬을 읽는 위치에 두거나 `AGENTS.md`에 추가하세요.

## AI 에이전트와 함께 (MCP)

`dq mcp`는 stdio로 MCP 서버를 시작합니다. Claude Code에 추가하려면:

```bash
claude mcp add dq -- dq mcp
```

다른 MCP 클라이언트(Cursor, LM Studio 등)에서는 다음 설정을 사용하세요.

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

에이전트는 다음 도구를 쓸 수 있습니다.

| 도구 | 기능 |
|---|---|
| `search_docs` | 심볼과 섹션을 찾습니다. 각 섹션의 텍스트를 반환합니다. |
| `get_page` | 섹션 하나를 Markdown으로 반환합니다. 경로에 `#anchor`가 없으면 페이지 전체를 반환합니다. |
| `list_docsets` | 설치된 문서 세트 목록을 보여 줍니다. |
| `find_docsets` | DevDocs 카탈로그에서 문서 세트를 찾습니다. |
| `install_docset` | DevDocs에서 문서 세트를 설치합니다. |

검색, 페이지, 문서 세트 목록은 오프라인에서 동작합니다. 네트워크가 필요할 수 있는 건 `find_docsets`와 `install_docset`뿐입니다.

## 시맨틱 검색 (선택)

시맨틱 검색은 단어뿐 아니라 의미로 섹션을 찾습니다. 기본값은 꺼짐입니다.

```bash
dq semantic on    # 모델(약 130 MB)을 내려받고 벡터를 만듭니다
dq semantic       # 상태를 봅니다
dq semantic off   # 끄고 모델과 벡터를 삭제합니다
```

dq는 [model2vec](https://github.com/MinishLab/model2vec)와 `minishlab/potion-retrieval-32M` 모델(MIT)을 사용합니다. 모델은 CPU에서 실행되며, 내려받은 뒤에는 네트워크가 필요 없습니다. 전문 검색과 시맨틱 검색 결과는 reciprocal rank fusion으로 합칩니다. 심볼 검색은 바뀌지 않습니다. TUI, `dq search`, MCP 모두 같은 검색을 사용합니다.

## dq와 비슷한 도구

- **[DevDocs](https://devdocs.io)는** dq가 문서를 가져오는 곳입니다. 브라우저 탭에서 문서를 보고 싶다면 DevDocs를 쓰세요. 터미널이나 에이전트에서 쓰고 싶다면 dq를 쓰세요.
- **[Zeal](https://zealdocs.org)과 [Dash](https://kapeli.com/dash)는** 오프라인 문서용 데스크톱 앱입니다. GUI를 선호한다면 이쪽을 쓰세요. dq는 터미널 도구이며, Dash 문서 세트가 아니라 DevDocs 문서 세트를 사용합니다.
- **[Context7](https://context7.com)은** 호스팅형 MCP 서비스입니다. DevDocs에 없는 여러 라이브러리의 문서가 있지만 네트워크가 필요합니다. dq는 내 컴퓨터에서 실행되고 오프라인에서도 동작하지만, DevDocs에 있는 문서만 제공합니다.

## 상태

**초기 버전(0.2).** dq는 동작하지만 아직 초기 단계입니다. 명령과 파일 형식은 버전마다 바뀔 수 있습니다. [변경 내역](../../CHANGELOG.md)을 참고하세요.

dq는 데이터를 `~/.local/share/dq`에 저장합니다. 다른 디렉터리를 쓰려면 `--data` 또는 `DQ_DATA`를 설정하세요.

## 라이선스

dq는 [MIT](../../LICENSE) 라이선스입니다. 문서는 [DevDocs](https://devdocs.io)에서 가져옵니다. 각 문서 세트는 고유한 라이선스와 저작자 표시를 그대로 유지합니다.

[이슈 열기](https://github.com/mikekosulin/dq/issues/new/choose) · [취약점 제보](../../SECURITY.md) · [기여하기](../../CONTRIBUTING.md) · [AI 정책](../../AI_POLICY.md)
