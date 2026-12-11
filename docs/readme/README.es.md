<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-es.webp"><img alt="dq: como jq, pero para documentación" src="../brand/banner-es-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · **Español** · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

**dq es búsqueda de documentación offline para tu terminal y tu agente de IA.**

Descarga una sola vez la documentación de Rust, Python, React o cualquiera de los ~860 docsets de [DevDocs](https://devdocs.io). A partir de ahí, dq busca en ella en tu equipo, sin red. Lees el resultado en una interfaz de terminal (TUI), en la shell, o tu agente lo lee a través de MCP.

Un solo binario en Rust. Licencia MIT. Sin cuenta y sin telemetría.

<img alt="Interfaz de terminal de dq: resultados a la izquierda, la página a la derecha" src="../screenshots/tui.webp">

## Para quién es

- **Programas con un modelo local** (Ollama, LM Studio). Los modelos pequeños se inventan APIs. Con dq, el modelo consulta la documentación real de la versión que tienes instalada, y no necesita internet.
- **Le preguntas a tu agente sobre documentación.** Conecta dq a Claude Code, Cursor u otro cliente MCP. El agente lee la documentación en lugar de adivinar.
- **Lees documentación en la terminal.** dq es como Dash, Zeal o DevDocs, pero sin salir de la terminal. No hace falta ningún agente.
- **Trabajas sin red:** en un avión, en un tren o en un entorno aislado (air-gapped).

## Inicio rápido

Con [Homebrew](https://brew.sh) en macOS o Linux:

```bash
brew install mikekosulin/tap/dq
```

O descarga un binario para macOS, Linux o Windows desde [Releases](https://github.com/mikekosulin/dq/releases), o compila dq desde el código fuente con la última versión estable de [Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Esto instala dos comandos: `dq` y `ddq`. Son el mismo programa. Usa `ddq` si tu sistema ya tiene otro `dq`.

Instala algo de documentación y empieza a buscar:

```bash
dq install rust python   # descargar de DevDocs (necesita red una sola vez)
dq                       # abrir la interfaz de terminal
```

Escribe `push`. Eso es todo.

## Tu propia documentación

Añade una carpeta con archivos Markdown (`.md`, `.mdx`) o HTML. Por ejemplo, la documentación de tu proyecto o de una biblioteca que DevDocs no tiene:

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq omite las carpetas ocultas, `node_modules` y `target`. Si no indicas `--name`, el docset toma el nombre de la carpeta. `dq update` vuelve a leer la carpeta. Tu documentación funciona como los demás docsets en la interfaz de terminal, en la shell y en MCP.

Muchos sitios de documentación publican [`llms.txt`](https://llmstxt.org). Añade uno por su URL:

```bash
dq add https://docs.astral.sh/uv/llms.txt     # descarga las páginas que enlaza llms.txt
dq add https://example.com/llms-full.txt      # un solo archivo: una página por cada título `#`
```

dq solo descarga los enlaces del mismo host que `llms.txt`. Después de la descarga, la documentación funciona sin red. `dq update` la vuelve a descargar.

## En la terminal

`dq` sin argumentos abre la interfaz en la terminal. La primera vez ofrece la documentación del proyecto de la carpeta actual; `dq setup` vuelve a mostrar esa pantalla. Hay tres pestañas: **search**, **docsets** (instalar, actualizar y quitar, con progreso) y **settings** (diseño, índice, colores, ratón, teclas de Vim, búsqueda semántica).

| Tecla | Acción |
|---|---|
| escribir | Buscar mientras escribes |
| `↑` `↓` | Elegir un resultado |
| `Enter` | Leer la página (`Tab` vuelve al cuadro de búsqueda) |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | Desplazar la página sin dejar de escribir |
| `Esc` | Salir del cuadro de búsqueda: después `1` `2` `3` cambian de pestaña. Otro `Esc` abre el menú |
| `Ctrl-O` | Pestaña siguiente |
| `?` | Todas las teclas |

En la página: `Space` y `b` avanzan una pantalla, `]` y `[` saltan entre títulos, `/` busca texto, `f` elige enlaces, `y` copia un bloque de código, `m` añade un marcador, `H` y `L` van atrás y adelante. El ratón también funciona: clic en pestañas, resultados, enlaces y el botón `⧉ copy` de los bloques de código; el borde entre paneles se puede arrastrar.

Para buscar en un solo docset, pon su nombre primero: `ruby hash` o `ruby:hash`. Funciona igual en `dq search` y en MCP.

## Desde la shell

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

La búsqueda de símbolos encuentra nombres exactos, prefijos, segmentos de ruta, subcadenas y coincidencias aproximadas (fuzzy). La búsqueda de texto completo ordena las secciones con BM25 ([tantivy](https://github.com/quickwit-oss/tantivy)).

Lee un resultado. Una ruta con `#anchor` muestra solo esa sección. Una ruta sin él muestra la página completa:

```bash
dq read rust/std/vec/struct.vec#method.push
```

Añade `--text` a `dq search` para mostrar el texto de cada sección en Markdown. Es la misma salida que da MCP. Si no hay coincidencias, `dq search` sale con el código 1. Los agentes y los scripts pueden usar `dq search --text` y `dq read` sin MCP.

Añade `--json` a `search`, `read`, `list` o `catalog` para obtener JSON:

```bash
dq search push --json | jq -r '.symbols[].path'
```

Gestiona tus docsets:

```bash
dq catalog react      # buscar docsets en el catálogo de DevDocs
dq install react~18   # instalar una versión concreta
dq install --project  # instalar la documentación del proyecto de esta carpeta, en las versiones que usa
dq list               # mostrar los docsets instalados
dq update             # actualizar los docsets desactualizados
dq add ./docs         # añadir tu propia documentación desde una carpeta o una URL de llms.txt
```

Ejecuta `dq --help` para ver todos los comandos.

## Con tu agente de IA (CLI)

Un agente con acceso a la shell puede usar dq directamente. `dq skill` muestra una skill para agentes. La skill le enseña los comandos al agente. Instálala para Claude Code:

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

Para otros agentes, pon el mismo archivo donde el agente lee las skills, o añádelo a `AGENTS.md`.

## Con tu agente de IA (MCP)

`dq mcp` inicia un servidor MCP por stdio. Añádelo a Claude Code:

```bash
claude mcp add dq -- dq mcp
```

Para otros clientes MCP (Cursor, LM Studio y otros), usa esta configuración:

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

El agente obtiene estas herramientas:

| Herramienta | Qué hace |
|---|---|
| `search_docs` | Busca símbolos y secciones. Devuelve el texto de cada sección. |
| `get_page` | Devuelve una sección en Markdown, o la página completa si la ruta no tiene `#anchor`. |
| `list_docsets` | Lista los docsets instalados. |
| `find_docsets` | Busca docsets en el catálogo de DevDocs. |
| `install_docset` | Instala un docset de DevDocs. |

La búsqueda, las páginas y la lista de docsets funcionan sin conexión. Solo `find_docsets` e `install_docset` pueden necesitar red.

## Búsqueda semántica (opcional)

La búsqueda semántica encuentra secciones por su significado, no solo por las palabras. Está desactivada por defecto.

```bash
dq semantic on    # descarga el modelo (~130 MB) y crea los vectores
dq semantic       # muestra el estado
dq semantic off   # lo desactiva y borra el modelo y los vectores
```

dq usa [model2vec](https://github.com/MinishLab/model2vec) con el modelo `minishlab/potion-retrieval-32M` (MIT). El modelo funciona en la CPU. Después de la descarga no necesita red. dq combina los resultados de texto completo y los semánticos con reciprocal rank fusion. La búsqueda de símbolos no cambia. La TUI, `dq search` y MCP usan la misma búsqueda.

## dq y herramientas similares

- **[DevDocs](https://devdocs.io)** es de donde dq saca su documentación. Usa DevDocs si quieres la documentación en una pestaña del navegador. Usa dq si la quieres en la terminal o en tu agente.
- **[Zeal](https://zealdocs.org) y [Dash](https://kapeli.com/dash)** son aplicaciones de escritorio para documentación offline. Úsalas si prefieres una interfaz gráfica. dq es una herramienta de terminal y usa docsets de DevDocs, no de Dash.
- **[Context7](https://context7.com)** es un servicio MCP alojado. Tiene documentación de muchas bibliotecas que DevDocs no tiene, pero necesita red. dq se ejecuta en tu equipo, funciona sin conexión y solo tiene lo que tiene DevDocs.

## Estado

**Versión temprana (0.1).** dq funciona, pero es joven. Los comandos y los formatos de archivo pueden cambiar entre versiones. Consulta el [registro de cambios](../../CHANGELOG.md).

dq guarda sus datos en `~/.local/share/dq`. Para usar otro directorio, indícalo con `--data` o `DQ_DATA`.

## Licencia

dq tiene licencia [MIT](../../LICENSE). La documentación viene de [DevDocs](https://devdocs.io). Cada docset conserva su propia licencia y atribución.

[Abrir un issue](https://github.com/mikekosulin/dq/issues/new/choose) · [Reportar una vulnerabilidad](../../SECURITY.md) · [Cómo contribuir](../../CONTRIBUTING.md) · [Política de IA](../../AI_POLICY.md)
