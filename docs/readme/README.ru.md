<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-ru.webp"><img alt="dq: как jq, только для документации" src="../brand/banner-ru-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · **Русский** · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

**dq — офлайн-поиск по документации в терминале и для вашего ИИ-агента.**

Один раз скачайте документацию по Rust, Python, React или любой другой из ~860 наборов (docsets) с [DevDocs](https://devdocs.io). Дальше dq ищет по ней прямо на вашем компьютере, без сети. Результат можно читать в TUI или в командной строке, а агент получает его через MCP.

Один бинарник на Rust. Лицензия MIT. Без аккаунта и без телеметрии.

<img alt="Терминальный интерфейс dq: результаты слева, страница справа" src="../screenshots/tui.webp">

## Кому пригодится

- **Вы пишете код с локальной моделью** (Ollama, LM Studio). Небольшие модели выдумывают API. С dq модель смотрит настоящую документацию для той версии, которую вы установили, и интернет ей не нужен.
- **Вы спрашиваете агента про документацию.** Подключите dq к Claude Code, Cursor или другому MCP-клиенту. Агент будет читать документацию, а не угадывать.
- **Вы читаете документацию в терминале.** dq работает как Dash, Zeal или DevDocs, только из терминала выходить не нужно. Никакой агент для этого не требуется.
- **Вы работаете без сети**: в самолёте, в поезде или в закрытом контуре.

## Быстрый старт

Через [Homebrew](https://brew.sh) на macOS или Linux:

```bash
brew install mikekosulin/tap/dq
```

Или скачайте бинарник для macOS, Linux или Windows со страницы [Releases](https://github.com/mikekosulin/dq/releases) или соберите dq из исходников. Для этого нужен последний стабильный [Rust](https://rustup.rs):

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Появятся две команды: `dq` и `ddq`. Это одна и та же программа. `ddq` пригодится, если в системе уже есть другой `dq`.

Установите документацию и начните искать:

```bash
dq install rust python   # скачать с DevDocs (сеть нужна один раз)
dq                       # открыть TUI
```

Наберите `push`. Готово.

## Своя документация

Добавьте папку с файлами Markdown (`.md`, `.mdx`) или HTML. Например, документацию вашего проекта или библиотеки, которой нет в DevDocs:

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq пропускает скрытые папки, `node_modules` и `target`. Если вы не задали `--name`, набор получает имя папки. `dq update` читает папку снова. Ваша документация работает как другие наборы: в TUI, в командной строке и в MCP.

Многие сайты с документацией публикуют [`llms.txt`](https://llmstxt.org). Добавьте такой файл по его URL:

```bash
dq add https://docs.astral.sh/uv/llms.txt     # скачать страницы, на которые ссылается llms.txt
dq add https://example.com/llms-full.txt      # один файл: страница на каждый заголовок `#`
```

dq скачивает только ссылки с того же хоста, что и `llms.txt`. После скачивания документация работает без сети. `dq update` скачивает её снова.

## В терминале

`dq` без аргументов открывает интерфейс в терминале. При первом запуске он предлагает документацию для проекта в текущей папке; `dq setup` открывает этот экран снова. В интерфейсе три вкладки: **search**, **docsets** (установка, обновление, удаление с прогрессом) и **settings** (раскладка, оглавление, цвета, мышь, клавиши Vim, умный поиск).

| Клавиша | Действие |
|---|---|
| ввод | Поиск по мере набора |
| `↑` `↓` | Выбрать результат |
| `Enter` | Читать страницу (`Tab` возвращает в поле поиска) |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | Листать страницу, не прерывая ввод |
| `Esc` | Выйти из поля поиска: затем `1` `2` `3` переключают вкладки. Второй `Esc` открывает меню |
| `Ctrl-O` | Следующая вкладка |
| `?` | Все клавиши |

На странице: `Space` и `b` листают экран, `]` и `[` переходят между заголовками, `/` ищет текст, `f` выбирает ссылки, `y` копирует блок кода, `m` добавляет закладку, `H` и `L` — назад и вперёд. Мышь тоже работает: клик по вкладкам, результатам, ссылкам, кнопке `⧉ copy` у блоков кода; границу между панелями можно тянуть.

Чтобы искать в одном наборе, поставьте его имя первым: `ruby hash` или `ruby:hash`. Так же это работает в `dq search` и в MCP.

## Из командной строки

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

Поиск по символам находит точные имена, префиксы, сегменты пути, подстроки и нечёткие совпадения. Полнотекстовый поиск ранжирует разделы по BM25 ([tantivy](https://github.com/quickwit-oss/tantivy)).

Прочитайте результат. Путь с `#anchor` выводит только этот раздел. Путь без него выводит страницу целиком:

```bash
dq read rust/std/vec/struct.vec#method.push
```

Добавьте `--text` к `dq search`, чтобы вывести текст каждого раздела в Markdown. Это тот же вывод, который даёт MCP. Если совпадений нет, `dq search` завершается с кодом 1. Агенты и скрипты могут использовать `dq search --text` и `dq read` без MCP.

Добавьте `--json` к `search`, `read`, `list` или `catalog`, чтобы получить JSON:

```bash
dq search push --json | jq -r '.symbols[].path'
```

Управление наборами:

```bash
dq catalog react      # найти наборы в каталоге DevDocs
dq install react~18   # установить конкретную версию
dq install --project  # установить документацию для проекта в этой папке, в тех версиях, которые он использует
dq list               # установленные наборы
dq update             # обновить устаревшие наборы
dq add ./docs         # добавить свою документацию из папки или по URL llms.txt
```

Все команды: `dq --help`.

## С ИИ-агентом (CLI)

Агент с доступом к командной строке может работать с dq напрямую. `dq skill` выводит навык (skill) для агента. Навык учит агента командам dq. Установите его для Claude Code:

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

Для других агентов положите этот же файл туда, где агент читает навыки, или добавьте его в `AGENTS.md`.

## С ИИ-агентом (MCP)

`dq mcp` запускает MCP-сервер через stdio. Подключение к Claude Code:

```bash
claude mcp add dq -- dq mcp
```

Для других MCP-клиентов (Cursor, LM Studio и т. д.) подойдёт такая конфигурация:

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

Агент получает такие инструменты:

| Инструмент | Что делает |
|---|---|
| `search_docs` | Ищет символы и разделы. Возвращает текст каждого раздела. |
| `get_page` | Возвращает один раздел в Markdown или страницу целиком, если в пути нет `#anchor`. |
| `list_docsets` | Показывает установленные наборы. |
| `find_docsets` | Ищет наборы в каталоге DevDocs. |
| `install_docset` | Устанавливает набор с DevDocs. |

Поиск, страницы и список наборов работают офлайн. Сеть может понадобиться только `find_docsets` и `install_docset`.

## Умный поиск (по желанию)

Умный поиск находит разделы по смыслу, а не только по словам. По умолчанию он выключен.

```bash
dq semantic on    # скачать модель (~130 МБ) и построить векторы
dq semantic       # показать состояние
dq semantic off   # выключить и удалить модель и векторы
```

dq использует [model2vec](https://github.com/MinishLab/model2vec) с моделью `minishlab/potion-retrieval-32M` (MIT). Модель работает на CPU, после скачивания сеть ей не нужна. dq объединяет результаты полнотекстового и смыслового поиска через reciprocal rank fusion. Поиск по символам не меняется. TUI, `dq search` и MCP используют один и тот же поиск.

## dq и похожие инструменты

- **[DevDocs](https://devdocs.io)** — источник документации для dq. Если удобнее читать документацию во вкладке браузера, берите DevDocs. Если в терминале или через агента — dq.
- **[Zeal](https://zealdocs.org) и [Dash](https://kapeli.com/dash)** — десктопные приложения для офлайн-документации. Если вам ближе GUI, выбирайте их. dq — инструмент для терминала, и он работает с наборами DevDocs, а не Dash.
- **[Context7](https://context7.com)** — облачный MCP-сервис. В нём есть документация по многим библиотекам, которых нет в DevDocs, но без сети он не работает. dq работает на вашем компьютере и без сети, но знает только то, что есть в DevDocs.

## Статус

**Ранняя версия (0.1).** dq работает, но он ещё молодой. Команды и форматы файлов могут меняться от версии к версии. Подробности — в [списке изменений](../../CHANGELOG.md).

dq хранит данные в `~/.local/share/dq`. Другую папку можно задать через `--data` или `DQ_DATA`.

## Лицензия

dq распространяется под лицензией [MIT](../../LICENSE). Документация берётся с [DevDocs](https://devdocs.io), и у каждого набора остаются своя лицензия и атрибуция.

[Открыть issue](https://github.com/mikekosulin/dq/issues/new/choose) · [Сообщить об уязвимости](../../SECURITY.md) · [Как помочь проекту](../../CONTRIBUTING.md) · [Политика по ИИ](../../AI_POLICY.md)
