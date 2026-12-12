<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-pt.webp"><img alt="dq: como o jq, mas para documentação" src="../brand/banner-pt-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português** · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

**dq é busca de documentação offline para o seu terminal e o seu agente de IA.**

Baixe uma vez a documentação de Rust, Python, React ou de qualquer um dos ~860 docsets do [DevDocs](https://devdocs.io). Depois disso, o dq faz a busca no seu computador, sem rede. Você lê o resultado numa interface de terminal (TUI), no shell, ou o seu agente lê via MCP.

Um único binário em Rust. Licença MIT. Sem conta, sem telemetria.

<img alt="Interface de terminal do dq: resultados à esquerda, a página à direita" src="../screenshots/tui.webp">

## Para quem é

- **Você programa com um modelo local** (Ollama, LM Studio). Modelos pequenos inventam APIs. Com o dq, o modelo consulta a documentação real da versão que você instalou, e não precisa de internet.
- **Você pergunta ao seu agente sobre documentação.** Conecte o dq ao Claude Code, ao Cursor ou a outro cliente MCP. O agente lê a documentação em vez de chutar.
- **Você lê documentação no terminal.** O dq é como o Dash, o Zeal ou o DevDocs, mas sem sair do terminal. Não precisa de agente.
- **Você trabalha sem rede:** no avião, no trem ou num ambiente isolado (air-gapped).

## Início rápido

Com o [Homebrew](https://brew.sh) no macOS ou no Linux:

```bash
brew install mikekosulin/tap/dq
```

Ou baixe um binário para macOS, Linux ou Windows em [Releases](https://github.com/mikekosulin/dq/releases), ou compile o dq a partir do código-fonte com a versão estável mais recente do [Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Isso instala dois comandos: `dq` e `ddq`. Os dois são o mesmo programa. Use `ddq` se o seu sistema já tiver outro `dq`.

Instale alguma documentação e comece a buscar:

```bash
dq install rust python   # baixar do DevDocs (precisa de rede uma única vez)
dq                       # abrir a interface de terminal
```

Digite `push`. É só isso.

## Sua própria documentação

Adicione uma pasta com arquivos Markdown (`.md`, `.mdx`) ou HTML. Por exemplo, a documentação do seu projeto ou de uma biblioteca que o DevDocs não tem:

```bash
dq add ./docs --name myapp
dq search myapp install
```

O dq ignora pastas ocultas, `node_modules` e `target`. Se você não usar `--name`, o docset recebe o nome da pasta. `dq update` lê a pasta de novo. A sua documentação funciona como os outros docsets na interface de terminal, no shell e no MCP.

Muitos sites de documentação publicam um [`llms.txt`](https://llmstxt.org). Adicione um pela URL:

```bash
dq add https://docs.astral.sh/uv/llms.txt     # baixa as páginas dos links do llms.txt
dq add https://example.com/llms-full.txt      # um só arquivo: uma página para cada título `#`
```

O dq baixa só os links que estão no mesmo host do `llms.txt`. Depois do download, a documentação funciona sem rede. `dq update` baixa a documentação de novo.

## No terminal

`dq` sem argumentos abre a interface no terminal. Na primeira vez, ele oferece a documentação do projeto na pasta atual; `dq setup` mostra essa tela de novo. Há três abas: **search**, **docsets** (instalar, atualizar e remover, com progresso) e **settings** (layout, sumário, cores, mouse, teclas do Vim, busca semântica).

| Tecla | Ação |
|---|---|
| digitar | Buscar enquanto digita |
| `↑` `↓` | Escolher um resultado |
| `Enter` | Ler a página (`Tab` volta para a caixa de busca) |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | Rolar a página sem parar de digitar |
| `Esc` | Sair da caixa de busca: depois `1` `2` `3` trocam de aba. Outro `Esc` abre o menu |
| `Ctrl-O` | Próxima aba |
| `?` | Todas as teclas |

Na página: `Space` e `b` rolam uma tela, `]` e `[` pulam entre títulos, `/` busca texto, `f` escolhe links, `y` copia um bloco de código, `m` adiciona um favorito, `H` e `L` voltam e avançam. O mouse também funciona: clique em abas, resultados, links e no botão `⧉ copy` dos blocos de código; a borda entre os painéis pode ser arrastada.

Para buscar em um só docset, coloque o nome dele primeiro: `ruby hash` ou `ruby:hash`. Funciona do mesmo jeito em `dq search` e no MCP.

## Pelo shell

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

A busca de símbolos encontra nomes exatos, prefixos, segmentos de caminho, substrings e correspondências aproximadas (fuzzy). A busca de texto completo ordena as seções com BM25 ([tantivy](https://github.com/quickwit-oss/tantivy)).

Leia um resultado. Um caminho com `#anchor` imprime só essa seção. Um caminho sem `#anchor` imprime a página inteira:

```bash
dq read rust/std/vec/struct.vec#method.push
```

Adicione `--text` ao `dq search` para imprimir o texto de cada seção em Markdown. O MCP retorna a mesma saída. Se nada corresponder, o `dq search` termina com o código de saída 1. Agentes e scripts podem usar `dq search --text` e `dq read` sem o MCP.

Adicione `--json` a `search`, `read`, `list` ou `catalog` para obter JSON:

```bash
dq search push --json | jq -r '.symbols[].path'
```

Gerencie seus docsets:

```bash
dq catalog react      # encontrar docsets no catálogo do DevDocs
dq install react~18   # instalar uma versão específica
dq install --project  # instalar a documentação do projeto nesta pasta, nas versões que ele usa
dq list               # mostrar os docsets instalados
dq update             # atualizar os docsets desatualizados
dq add ./docs         # adicionar sua própria documentação de uma pasta ou de uma URL llms.txt
```

Rode `dq --help` para ver todos os comandos.

## Com o seu agente de IA (CLI)

Um agente com acesso a um shell pode usar o dq diretamente. `dq skill` imprime uma skill de agente que ensina os comandos ao agente. Instale-a no Claude Code:

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

Para outros agentes, coloque o mesmo arquivo onde o agente lê as skills, ou adicione-o ao `AGENTS.md`.

## Com o seu agente de IA (MCP)

`dq mcp` inicia um servidor MCP via stdio. Adicione ao Claude Code:

```bash
claude mcp add dq -- dq mcp
```

Para outros clientes MCP (Cursor, LM Studio e outros), use esta configuração:

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

O agente ganha estas ferramentas:

| Ferramenta | O que faz |
|---|---|
| `search_docs` | Encontra símbolos e seções. Retorna o texto de cada seção. |
| `get_page` | Retorna uma seção em Markdown, ou a página inteira se o caminho não tiver `#anchor`. |
| `list_docsets` | Lista os docsets instalados. |
| `find_docsets` | Encontra docsets no catálogo do DevDocs. |
| `install_docset` | Instala um docset do DevDocs. |

A busca, as páginas e a lista de docsets funcionam offline. Só `find_docsets` e `install_docset` podem precisar de rede.

## Busca semântica (opcional)

A busca semântica encontra seções pelo significado, não só pelas palavras. Ela vem desativada.

```bash
dq semantic on    # baixa o modelo (~130 MB) e cria os vetores
dq semantic       # mostra o estado
dq semantic off   # desativa e apaga o modelo e os vetores
```

O dq usa o [model2vec](https://github.com/MinishLab/model2vec) com o modelo `minishlab/potion-retrieval-32M` (MIT). O modelo roda na CPU. Depois do download, não precisa de rede. O dq combina os resultados de texto completo e os semânticos com reciprocal rank fusion. A busca de símbolos não muda. A TUI, o `dq search` e o MCP usam a mesma busca.

## dq e ferramentas parecidas

- **[DevDocs](https://devdocs.io)** é de onde o dq tira a documentação. Use o DevDocs se quiser a documentação numa aba do navegador. Use o dq se quiser no terminal ou no seu agente.
- **[Zeal](https://zealdocs.org) e [Dash](https://kapeli.com/dash)** são apps de desktop para documentação offline. Use-os se preferir uma interface gráfica. O dq é uma ferramenta de terminal e usa docsets do DevDocs, não do Dash.
- **[Context7](https://context7.com)** é um serviço MCP hospedado. Tem documentação de muitas bibliotecas que o DevDocs não tem, mas precisa de rede. O dq roda no seu computador, funciona offline e tem só o que o DevDocs tem.

## Status

**Versão inicial (0.2).** O dq funciona, mas ainda é jovem. Comandos e formatos de arquivo podem mudar entre versões. Veja o [changelog](../../CHANGELOG.md).

O dq guarda os dados em `~/.local/share/dq`. Para usar outro diretório, defina `--data` ou `DQ_DATA`.

## Licença

O dq é [MIT](../../LICENSE). A documentação vem do [DevDocs](https://devdocs.io). Cada docset mantém sua própria licença e atribuição.

[Abrir uma issue](https://github.com/mikekosulin/dq/issues/new/choose) · [Reportar uma vulnerabilidade](../../SECURITY.md) · [Como contribuir](../../CONTRIBUTING.md) · [Política de IA](../../AI_POLICY.md)
