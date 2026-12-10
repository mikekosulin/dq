<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-es.webp"><img alt="dq: como jq, pero para documentación" src="../brand/banner-es-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#estado) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · **Español** · [Français](README.fr.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

dq busca documentación en tu ordenador. Funciona sin conexión a la red. Es para ti y para tus herramientas de IA.

Escribe `push` y dq muestra `Vec::push`. Escribe una pregunta con tus palabras y dq muestra la sección correcta. dq es un solo binario en Rust. No tiene cuenta ni telemetría. Tus consultas se quedan en tu ordenador.

- **Modelos locales**: un modelo pequeño en Ollama o LM Studio recibe el texto exacto de la versión correcta. No tiene que adivinar la API.
- **Sin red**: dq funciona en un avión, en un tren y en una red aislada. Un docset es un conjunto de archivos. Puedes copiarlo a otro ordenador.
- **Usuarios de terminal**: dq busca símbolos como [DevDocs](https://devdocs.io). No sales de la terminal.

### Estado

**Prerrelease.** Estamos probando la idea. No hay versiones ni paquetes. Los comandos y los formatos de archivo pueden cambiar.

dq ya puede hacer estas tareas:

- Importar un docset de [DevDocs](https://devdocs.io) desde sus archivos `index.json` y `db.json`.
- Buscar símbolos: coincidencia exacta, prefijo, segmento, subcadena y coincidencia aproximada.
- Buscar texto en la documentación (BM25, [tantivy](https://github.com/quickwit-oss/tantivy)).

El comando `ddq` es el mismo programa que `dq`. Usa `ddq` si tu sistema ya tiene otro comando `dq`.

### Instalar desde el código fuente

Necesitas la última versión estable de Rust.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Este comando instala `dq` y `ddq` en `~/.cargo/bin`.

### Empezar

1. Descarga `index.json` y `db.json` de un docset de DevDocs en una carpeta, por ejemplo `./rust`. Los archivos están en `https://documents.devdocs.io/rust/index.json` y `https://documents.devdocs.io/rust/db.json`.
2. Importa el docset:

   ```bash
   dq import rust ./rust
   ```

3. Busca:

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. Muestra los docsets instalados:

   ```bash
   dq list
   ```

dq guarda sus datos en `~/.local/share/dq`. Para usar otra carpeta, usa `--data` o `DQ_DATA`. Para ver todos los comandos, escribe `dq --help`.

### Estructura

| Crate | Función |
|---|---|
| `dq-core` | Docsets, entradas, páginas y fragmentos. El ID de un fragmento es un hash de su texto. |
| `dq-ingest-devdocs` | Lee el JSON de DevDocs. Convierte las páginas a Markdown. Divide las páginas en secciones. |
| `dq-search` | La interfaz `SearchBackend`, la búsqueda de símbolos, la fusión de rankings y los tests que cada motor debe pasar. |
| `dq-search-tantivy` | El motor de texto completo integrado. |
| `dq-cli` | Los comandos `dq` y `ddq`. |

Un paquete de docset contiene la documentación, no el índice de un motor de búsqueda. Así puedes cambiar el motor y crear un índice nuevo con el mismo paquete.

**Licencias de la documentación.** Cada docset tiene su propia licencia y atribución de sus autores y de DevDocs. `dq` tiene la licencia [MIT](../../LICENSE).

¿Te gusta dq? [Dale una estrella](https://github.com/mikekosulin/dq) · ¿Tienes una idea o un error? [Abre un issue](https://github.com/mikekosulin/dq/issues/new/choose) · ¿Encontraste una vulnerabilidad? [Repórtala en privado](../../SECURITY.md)

[Cambios](../../CHANGELOG.md) · [Contribuir](../../CONTRIBUTING.md) · [Política de IA](../../AI_POLICY.md) · [MIT](../../LICENSE)
