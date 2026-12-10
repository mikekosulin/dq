<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-fr.webp"><img alt="dq : comme jq, mais pour la doc" src="../brand/banner-fr-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Status: prerelease](https://img.shields.io/badge/status-prerelease-orange.svg)](#statut) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE) [![Stars](https://img.shields.io/github/stars/mikekosulin/dq?style=social)](https://github.com/mikekosulin/dq)

[English](../../README.md) · [Español](README.es.md) · **Français** · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

dq trouve la documentation sur votre ordinateur. Il fonctionne sans connexion réseau. Il est fait pour vous et pour vos outils d'IA.

Tapez `push` et dq affiche `Vec::push`. Tapez une question en langage courant et dq affiche la bonne section. dq est un seul binaire Rust. Il n'a ni compte ni télémétrie. Vos requêtes restent sur votre ordinateur.

- **Modèles locaux** : un petit modèle dans Ollama ou LM Studio reçoit le texte exact de la bonne version. Il n'a pas à deviner l'API.
- **Sans réseau** : dq fonctionne en avion, en train et dans un réseau isolé. Un docset est un ensemble de fichiers. Vous pouvez le copier sur un autre ordinateur.
- **Utilisateurs du terminal** : dq trouve les symboles comme [DevDocs](https://devdocs.io). Vous ne quittez pas le terminal.

### Statut

**Préversion.** Nous testons l'idée. Il n'y a ni version ni paquet. Les commandes et les formats de fichiers peuvent changer.

dq sait déjà faire ces tâches :

- Importer un docset [DevDocs](https://devdocs.io) depuis ses fichiers `index.json` et `db.json`.
- Trouver des symboles : correspondance exacte, préfixe, segment, sous-chaîne et correspondance approximative.
- Trouver du texte dans la documentation (BM25, [tantivy](https://github.com/quickwit-oss/tantivy)).

La commande `ddq` est le même programme que `dq`. Utilisez `ddq` si votre système a déjà une autre commande `dq`.

### Installer depuis les sources

Il faut la dernière version stable de Rust.

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Cette commande installe `dq` et `ddq` dans `~/.cargo/bin`.

### Démarrer

1. Téléchargez `index.json` et `db.json` d'un docset DevDocs dans un dossier, par exemple `./rust`. Les fichiers sont à `https://documents.devdocs.io/rust/index.json` et `https://documents.devdocs.io/rust/db.json`.
2. Importez le docset :

   ```bash
   dq import rust ./rust
   ```

3. Cherchez :

   ```bash
   dq search push
   dq search "remove last element" -d rust
   ```

4. Affichez les docsets installés :

   ```bash
   dq list
   ```

dq garde ses données dans `~/.local/share/dq`. Pour utiliser un autre dossier, utilisez `--data` ou `DQ_DATA`. Pour voir toutes les commandes, tapez `dq --help`.

### Structure

| Crate | Fonction |
|---|---|
| `dq-core` | Docsets, entrées, pages et fragments. L'ID d'un fragment est un hash de son texte. |
| `dq-ingest-devdocs` | Lit le JSON de DevDocs. Convertit les pages en Markdown. Divise les pages en sections. |
| `dq-search` | L'interface `SearchBackend`, la recherche de symboles, la fusion de classements et les tests que chaque moteur doit passer. |
| `dq-search-tantivy` | Le moteur plein texte intégré. |
| `dq-cli` | Les commandes `dq` et `ddq`. |

Un paquet de docset contient la documentation, pas l'index d'un moteur de recherche. Ainsi, vous pouvez changer de moteur et créer un nouvel index avec le même paquet.

**Licences de la documentation.** Chaque docset a sa propre licence et son attribution, de ses auteurs et de DevDocs. `dq` a la licence [MIT](../../LICENSE).

dq vous plaît ? [Donnez une étoile](https://github.com/mikekosulin/dq) · Une idée ou un bug ? [Ouvrez une issue](https://github.com/mikekosulin/dq/issues/new/choose) · Une vulnérabilité ? [Signalez-la en privé](../../SECURITY.md)

[Changements](../../CHANGELOG.md) · [Contribuer](../../CONTRIBUTING.md) · [Politique IA](../../AI_POLICY.md) · [MIT](../../LICENSE)
