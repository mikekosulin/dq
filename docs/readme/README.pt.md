<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-pt.webp"><img alt="dq: como o jq, mas para documentação" src="../brand/banner-pt-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#status) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português** · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

O dq encontra documentação no seu computador. Ele funciona sem conexão de rede. Ele é para você e para suas ferramentas de IA.

Digite `push` e o dq mostra `Vec::push`. Digite uma pergunta com suas palavras e o dq mostra a seção correta. O dq é um único binário em Rust. Não tem conta nem telemetria. Suas consultas ficam no seu computador.

- **Modelos locais**: um modelo pequeno no Ollama ou LM Studio recebe o texto exato da versão correta. Ele não precisa adivinhar a API.
- **Sem rede**: o dq funciona no avião, no trem e numa rede isolada. Um docset é um conjunto de arquivos. Você pode copiá-lo para outro computador.
- **Usuários de terminal**: o dq encontra símbolos como o [DevDocs](https://devdocs.io). Você não sai do terminal.

### Status

**Pré-lançamento.** Estamos testando a ideia. Não há versões nem pacotes. Os comandos e os formatos de arquivo podem mudar.

O dq já faz estas tarefas:

- Importar um docset do [DevDocs](https://devdocs.io) a partir dos arquivos `index.json` e `db.json`.
- Encontrar símbolos: correspondência exata, prefixo, segmento, substring e correspondência aproximada.
- Encontrar texto na documentação (BM25, [tantivy](https://github.com/quickwit-oss/tantivy)).

O comando `ddq` é o mesmo programa que `dq`. Use `ddq` se o seu sistema já tem outro comando `dq`.

### Instalar a partir do código

Você precisa da última versão estável do Rust.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Este comando instala `dq` e `ddq` em `~/.cargo/bin`.

### Começar

1. Baixe `index.json` e `db.json` de um docset do DevDocs para uma pasta, por exemplo `./rust`. Os arquivos estão em `https://documents.devdocs.io/rust/index.json` e `https://documents.devdocs.io/rust/db.json`.
2. Importe o docset:

   ```bash
   dq import rust ./rust
   ```

3. Busque:

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. Mostre os docsets instalados:

   ```bash
   dq list
   ```

O dq guarda os dados em `~/.local/share/dq`. Para usar outra pasta, use `--data` ou `DQ_DATA`. Para ver todos os comandos, digite `dq --help`.

### Estrutura

| Crate | Função |
|---|---|
| `dq-core` | Docsets, entradas, páginas e trechos. O ID de um trecho é um hash do seu texto. |
| `dq-ingest-devdocs` | Lê o JSON do DevDocs. Converte as páginas para Markdown. Divide as páginas em seções. |
| `dq-search` | A interface `SearchBackend`, a busca de símbolos, a fusão de rankings e os testes que cada motor precisa passar. |
| `dq-search-tantivy` | O motor de texto completo embutido. |
| `dq-cli` | Os comandos `dq` e `ddq`. |

Um pacote de docset contém a documentação, não o índice de um motor de busca. Assim você pode trocar o motor e criar um índice novo com o mesmo pacote.

**Licenças da documentação.** Cada docset tem sua própria licença e atribuição, dos autores e do DevDocs. O `dq` tem a licença [MIT](../../LICENSE).

Gostou do dq? [Dê uma estrela](https://github.com/mikekosulin/dq) · Tem uma ideia ou um bug? [Abra uma issue](https://github.com/mikekosulin/dq/issues/new/choose) · Encontrou uma vulnerabilidade? [Reporte em privado](../../SECURITY.md)

[Mudanças](../../CHANGELOG.md) · [Contribuir](../../CONTRIBUTING.md) · [Política de IA](../../AI_POLICY.md) · [MIT](../../LICENSE)
