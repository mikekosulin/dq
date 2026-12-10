<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-ru.webp"><img alt="dq: как jq, только для документации" src="../brand/banner-ru-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#статус) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português](README.pt.md) · **Русский** · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

dq ищет документацию на вашем компьютере. Он работает без сети. Он для вас и для ваших ИИ-инструментов.

Наберите `push`, и dq покажет `Vec::push`. Задайте вопрос своими словами, и dq покажет нужный раздел. dq — это один бинарник на Rust. В нём нет аккаунта и нет телеметрии. Ваши запросы остаются на вашем компьютере.

- **Локальные модели**: небольшая модель в Ollama или LM Studio получает точный текст нужной версии. Ей не нужно угадывать API.
- **Без сети**: dq работает в самолёте, в поезде и в закрытом контуре. Набор документации — это набор файлов. Его можно скопировать на другой компьютер.
- **Пользователи терминала**: dq ищет символы, как [DevDocs](https://devdocs.io). Из терминала выходить не нужно.

### Статус

**Пре-релиз.** Мы проверяем идею. Релизов и пакетов нет. Команды и форматы файлов могут измениться.

Что dq уже умеет:

- Импортировать набор документации [DevDocs](https://devdocs.io) из файлов `index.json` и `db.json`.
- Искать символы: точное совпадение, префикс, сегмент, подстрока и нечёткое совпадение.
- Искать текст в документации (BM25, [tantivy](https://github.com/quickwit-oss/tantivy)).

Команда `ddq` — это та же программа, что и `dq`. Используйте `ddq`, если в системе уже есть другая команда `dq`.

### Установка из исходников

Нужна последняя стабильная версия Rust.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Эта команда ставит `dq` и `ddq` в `~/.cargo/bin`.

### Начало работы

1. Скачайте `index.json` и `db.json` набора документации DevDocs в папку, например `./rust`. Файлы лежат по адресам `https://documents.devdocs.io/rust/index.json` и `https://documents.devdocs.io/rust/db.json`.
2. Импортируйте набор:

   ```bash
   dq import rust ./rust
   ```

3. Ищите:

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. Посмотрите установленные наборы:

   ```bash
   dq list
   ```

dq хранит данные в `~/.local/share/dq`. Чтобы задать другую папку, используйте `--data` или `DQ_DATA`. Все команды: `dq --help`.

### Структура

| Крейт | Назначение |
|---|---|
| `dq-core` | Наборы документации, записи, страницы и фрагменты. ID фрагмента — это хэш его текста. |
| `dq-ingest-devdocs` | Читает JSON DevDocs. Переводит страницы в Markdown. Делит страницы на разделы. |
| `dq-search` | Интерфейс `SearchBackend`, поиск по символам, слияние рейтингов и тесты, которые должен пройти каждый движок. |
| `dq-search-tantivy` | Встроенный полнотекстовый движок. |
| `dq-cli` | Команды `dq` и `ddq`. |

Пакет набора документации хранит саму документацию, а не индекс поискового движка. Поэтому движок можно заменить и построить новый индекс из того же пакета.

**Лицензии документации.** У каждого набора своя лицензия и атрибуция от авторов и DevDocs. Сам `dq` распространяется под лицензией [MIT](../../LICENSE).

Нравится dq? [Поставьте звезду](https://github.com/mikekosulin/dq) · Есть идея или баг? [Откройте issue](https://github.com/mikekosulin/dq/issues/new/choose) · Нашли уязвимость? [Сообщите приватно](../../SECURITY.md)

[Изменения](../../CHANGELOG.md) · [Как помочь](../../CONTRIBUTING.md) · [Политика по ИИ](../../AI_POLICY.md) · [MIT](../../LICENSE)
