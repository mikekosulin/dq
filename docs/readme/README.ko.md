<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-ko.webp"><img alt="dq: 문서를 위한 jq" src="../brand/banner-ko-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#상태) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · **한국어**

dq는 내 컴퓨터에서 문서를 찾습니다. 네트워크 연결 없이 작동합니다. 당신과 AI 도구를 위한 도구입니다.

`push`를 입력하면 dq가 `Vec::push`를 보여줍니다. 평소 말로 질문하면 dq가 맞는 섹션을 보여줍니다. dq는 Rust 단일 바이너리입니다. 계정도 텔레메트리도 없습니다. 검색 내용은 내 컴퓨터에 남습니다.

- **로컬 모델**: Ollama나 LM Studio의 작은 모델이 올바른 버전의 정확한 텍스트를 받습니다. API를 추측할 필요가 없습니다.
- **네트워크 없이**: dq는 비행기, 기차, 망 분리 환경에서 작동합니다. 문서 세트는 파일 묶음입니다. 다른 컴퓨터로 복사할 수 있습니다.
- **터미널 사용자**: dq는 [DevDocs](https://devdocs.io)처럼 심볼을 찾습니다. 터미널을 떠나지 않아도 됩니다.

### 상태

**프리릴리스.** 아이디어를 검증하고 있습니다. 릴리스와 패키지가 없습니다. 명령과 파일 형식은 바뀔 수 있습니다.

dq가 지금 할 수 있는 일:

- `index.json`과 `db.json` 파일에서 [DevDocs](https://devdocs.io) 문서 세트를 가져옵니다.
- 심볼 찾기: 정확 일치, 접두사, 세그먼트, 부분 문자열, 퍼지 일치.
- 문서 본문 찾기 (BM25, [tantivy](https://github.com/quickwit-oss/tantivy)).

`ddq` 명령은 `dq`와 같은 프로그램입니다. 시스템에 다른 `dq` 명령이 있으면 `ddq`를 사용하세요.

### 소스에서 설치

최신 안정 버전의 Rust가 필요합니다.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

이 명령은 `dq`와 `ddq`를 `~/.cargo/bin`에 설치합니다.

### 시작하기

1. DevDocs 문서 세트의 `index.json`과 `db.json`을 폴더(예: `./rust`)에 내려받습니다. 파일은 `https://documents.devdocs.io/rust/index.json`과 `https://documents.devdocs.io/rust/db.json`에 있습니다.
2. 문서 세트를 가져옵니다:

   ```bash
   dq import rust ./rust
   ```

3. 검색합니다:

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. 설치된 문서 세트를 봅니다:

   ```bash
   dq list
   ```

dq는 데이터를 `~/.local/share/dq`에 저장합니다. 다른 폴더를 쓰려면 `--data` 또는 `DQ_DATA`를 지정하세요. 모든 명령: `dq --help`.

### 구조

| 크레이트 | 역할 |
|---|---|
| `dq-core` | 문서 세트, 항목, 페이지, 청크. 청크 ID는 텍스트의 해시입니다. |
| `dq-ingest-devdocs` | DevDocs JSON을 읽고, 페이지를 Markdown으로 바꾸고, 섹션으로 나눕니다. |
| `dq-search` | `SearchBackend` 인터페이스, 심볼 검색, 순위 융합, 모든 백엔드가 통과해야 하는 테스트. |
| `dq-search-tantivy` | 내장 전문 검색 백엔드. |
| `dq-cli` | `dq`와 `ddq` 명령. |

문서 세트 팩에는 검색 엔진의 인덱스가 아니라 문서 자체가 들어 있습니다. 그래서 백엔드를 바꾸고 같은 팩으로 새 인덱스를 만들 수 있습니다.

**문서 라이선스.** 각 문서 세트에는 작성자와 DevDocs의 라이선스와 저작자 표시가 있습니다. `dq` 자체는 [MIT](../../LICENSE) 라이선스입니다.

dq가 마음에 드나요? [Star 주기](https://github.com/mikekosulin/dq) · 아이디어나 버그? [issue 열기](https://github.com/mikekosulin/dq/issues/new/choose) · 보안 취약점? [비공개 제보](../../SECURITY.md)

[변경 기록](../../CHANGELOG.md) · [기여하기](../../CONTRIBUTING.md) · [AI 정책](../../AI_POLICY.md) · [MIT](../../LICENSE)
