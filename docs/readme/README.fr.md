<h1><picture><source media="(prefers-color-scheme: dark)" srcset="../brand/banner-fr.webp"><img alt="dq : comme jq, mais pour la doc" src="../brand/banner-fr-light.webp"></picture></h1>

[![CI](https://github.com/mikekosulin/dq/actions/workflows/ci.yml/badge.svg)](https://github.com/mikekosulin/dq/actions/workflows/ci.yml) [![Release](https://img.shields.io/github/v/release/mikekosulin/dq)](https://github.com/mikekosulin/dq/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](../../LICENSE)

[English](../../README.md) · [Español](README.es.md) · **Français** · [Português](README.pt.md) · [Русский](README.ru.md) · [中文](README.zh.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

**dq, c'est la recherche de documentation hors ligne pour votre terminal et votre agent IA.**

Téléchargez une seule fois la doc de Rust, Python, React ou de n'importe lequel des ~860 docsets de [DevDocs](https://devdocs.io). Ensuite, dq fait ses recherches sur votre machine, sans réseau. Vous lisez le résultat dans une interface terminal (TUI), dans le shell, ou votre agent le lit via MCP.

Un seul binaire Rust. Licence MIT. Pas de compte, pas de télémétrie.

<img alt="Interface terminal de dq : résultats à gauche, page à droite" src="../screenshots/tui.webp">

## À qui s'adresse dq

- **Vous codez avec un modèle local** (Ollama, LM Studio). Les petits modèles inventent des API. Avec dq, le modèle consulte la vraie doc de la version que vous avez installée, et il n'a pas besoin d'internet.
- **Vous posez des questions sur la doc à votre agent.** Connectez dq à Claude Code, Cursor ou un autre client MCP. L'agent lit la doc au lieu de deviner.
- **Vous lisez la doc dans le terminal.** dq ressemble à Dash, Zeal ou DevDocs, mais sans quitter le terminal. Pas besoin d'agent.
- **Vous travaillez sans réseau :** en avion, en train ou dans un environnement isolé (air-gapped).

## Démarrage rapide

Avec [Homebrew](https://brew.sh) sur macOS ou Linux :

```bash
brew install mikekosulin/tap/dq
```

Ou téléchargez un binaire pour macOS, Linux ou Windows depuis [Releases](https://github.com/mikekosulin/dq/releases), ou compilez dq depuis les sources avec la dernière version stable de [Rust](https://rustup.rs) :

```bash
cargo install --locked --git https://github.com/mikekosulin/dq dq-cli
```

Cela installe deux commandes : `dq` et `ddq`. C'est le même programme. Utilisez `ddq` si votre système a déjà un autre `dq`.

Installez de la doc et lancez une recherche :

```bash
dq install rust python   # télécharger depuis DevDocs (réseau nécessaire une seule fois)
dq                       # ouvrir l'interface terminal
```

Tapez `push`. C'est tout.

## Votre propre doc

Ajoutez un dossier avec des fichiers Markdown (`.md`, `.mdx`) ou HTML. Par exemple, la doc de votre projet ou d'une bibliothèque absente de DevDocs :

```bash
dq add ./docs --name myapp
dq search myapp install
```

dq ignore les dossiers cachés, `node_modules` et `target`. Si vous ne passez pas `--name`, le docset prend le nom du dossier. `dq update` relit le dossier. Votre doc fonctionne comme les autres docsets dans l'interface terminal, dans le shell et dans MCP.

Beaucoup de sites de doc publient un fichier [`llms.txt`](https://llmstxt.org). Ajoutez-en un par son URL :

```bash
dq add https://docs.astral.sh/uv/llms.txt     # télécharge les pages vers lesquelles pointe llms.txt
dq add https://example.com/llms-full.txt      # un seul fichier : une page pour chaque titre `#`
```

dq télécharge seulement les liens qui sont sur le même hôte que `llms.txt`. Après le téléchargement, la doc fonctionne sans réseau. `dq update` la télécharge de nouveau.

## Dans le terminal

`dq` sans argument ouvre l'interface dans le terminal. Au premier lancement, il propose la documentation du projet du dossier courant ; `dq setup` rouvre cet écran. Il y a trois onglets : **search**, **docsets** (installer, mettre à jour et supprimer, avec la progression) et **settings** (disposition, plan, couleurs, souris, touches Vim, recherche sémantique).

| Touche | Action |
|---|---|
| saisie | Recherche pendant la frappe |
| `↑` `↓` | Choisir un résultat |
| `Enter` | Lire la page (`Tab` revient au champ de recherche) |
| `Ctrl-D` `Ctrl-U` `PgDn` `PgUp` | Faire défiler la page sans quitter la saisie |
| `Esc` | Quitter le champ de recherche : ensuite `1` `2` `3` changent d'onglet. Un second `Esc` ouvre le menu |
| `Ctrl-O` | Onglet suivant |
| `?` | Toutes les touches |

Dans la page : `Space` et `b` défilent d'un écran, `]` et `[` passent d'un titre à l'autre, `/` cherche du texte, `f` choisit les liens, `y` copie un bloc de code, `m` ajoute un signet, `H` et `L` reculent et avancent. La souris marche aussi : clic sur les onglets, les résultats, les liens et le bouton `⧉ copy` des blocs de code ; la bordure entre les panneaux se déplace.

Pour chercher dans un seul docset, mettez son nom en premier : `ruby hash` ou `ruby:hash`. Cela marche de la même façon dans `dq search` et dans MCP.

## Depuis le shell

```console
$ dq search push --limit 2
Symbols:
  std::vec::Vec::push                      rust/std/vec/struct.vec#method.push  [std::vec]
  std::vec::Vec::push_mut                  rust/std/vec/struct.vec#method.push_mut  [std::vec]
Docs:
   25.60  rust/book/ch08-02-strings  Storing UTF-8 Encoded Text with Strings › Updating a String › Appending with `push_str` or `push`
    8.33  rust/std/path/struct.pathbuf  Struct PathBuf › Examples
```

La recherche de symboles trouve les noms exacts, les préfixes, les segments de chemin, les sous-chaînes et les correspondances approximatives. La recherche plein texte classe les sections avec BM25 ([tantivy](https://github.com/quickwit-oss/tantivy)).

Lisez un résultat. Un chemin avec `#anchor` affiche seulement cette section. Un chemin sans `#anchor` affiche la page complète :

```bash
dq read rust/std/vec/struct.vec#method.push
```

Ajoutez `--text` à `dq search` pour afficher le texte de chaque section en Markdown. MCP renvoie la même sortie. Si rien ne correspond, `dq search` se termine avec le code de sortie 1. Les agents et les scripts peuvent utiliser `dq search --text` et `dq read` sans MCP.

Ajoutez `--json` à `search`, `read`, `list` ou `catalog` pour obtenir du JSON :

```bash
dq search push --json | jq -r '.symbols[].path'
```

Gérez vos docsets :

```bash
dq catalog react      # chercher des docsets dans le catalogue DevDocs
dq install react~18   # installer une version précise
dq install --project  # installer la doc du projet de ce dossier, dans les versions qu'il utilise
dq list               # afficher les docsets installés
dq update             # mettre à jour les docsets obsolètes
dq add ./docs         # ajouter votre propre doc depuis un dossier ou une URL llms.txt
```

Lancez `dq --help` pour voir toutes les commandes.

## Avec votre agent IA (CLI)

Un agent qui a accès à un shell peut utiliser dq directement. `dq skill` affiche une skill d'agent qui explique les commandes à l'agent. Installez-la pour Claude Code :

```bash
mkdir -p ~/.claude/skills/dq && dq skill > ~/.claude/skills/dq/SKILL.md
```

Pour les autres agents, mettez le même fichier là où l'agent lit ses skills, ou ajoutez-le à `AGENTS.md`.

## Avec votre agent IA (MCP)

`dq mcp` démarre un serveur MCP sur stdio. Ajoutez-le à Claude Code :

```bash
claude mcp add dq -- dq mcp
```

Pour les autres clients MCP (Cursor, LM Studio, etc.), utilisez cette configuration :

```json
{ "mcpServers": { "dq": { "command": "dq", "args": ["mcp"] } } }
```

L'agent dispose de ces outils :

| Outil | Rôle |
|---|---|
| `search_docs` | Trouve des symboles et des sections. Renvoie le texte de chaque section. |
| `get_page` | Renvoie une section en Markdown, ou la page complète si le chemin n'a pas de `#anchor`. |
| `list_docsets` | Liste les docsets installés. |
| `find_docsets` | Trouve des docsets dans le catalogue DevDocs. |
| `install_docset` | Installe un docset depuis DevDocs. |

La recherche, les pages et la liste des docsets fonctionnent hors ligne. Seuls `find_docsets` et `install_docset` peuvent avoir besoin du réseau.

## Recherche sémantique (optionnelle)

La recherche sémantique trouve les sections par leur sens, pas seulement par leurs mots. Elle est désactivée par défaut.

```bash
dq semantic on    # télécharge le modèle (~130 Mo) et crée les vecteurs
dq semantic       # affiche l'état
dq semantic off   # désactive et supprime le modèle et les vecteurs
```

dq utilise [model2vec](https://github.com/MinishLab/model2vec) avec le modèle `minishlab/potion-retrieval-32M` (MIT). Le modèle tourne sur le CPU. Après le téléchargement, il n'a pas besoin du réseau. dq combine les résultats plein texte et sémantiques avec reciprocal rank fusion. La recherche de symboles ne change pas. La TUI, `dq search` et MCP utilisent la même recherche.

## dq et les outils similaires

- **[DevDocs](https://devdocs.io)** est la source de la doc de dq. Prenez DevDocs si vous voulez la doc dans un onglet du navigateur. Prenez dq si vous la voulez dans le terminal ou dans votre agent.
- **[Zeal](https://zealdocs.org) et [Dash](https://kapeli.com/dash)** sont des applications de bureau pour la doc hors ligne. Utilisez-les si vous préférez une interface graphique. dq est un outil pour le terminal, et il utilise les docsets de DevDocs, pas ceux de Dash.
- **[Context7](https://context7.com)** est un service MCP hébergé. Il couvre beaucoup de bibliothèques absentes de DevDocs, mais il a besoin du réseau. dq tourne sur votre machine, fonctionne hors ligne et ne contient que ce que DevDocs propose.

## Statut

**Première version (0.2).** dq fonctionne, mais il est jeune. Les commandes et les formats de fichiers peuvent changer d'une version à l'autre. Voir le [changelog](../../CHANGELOG.md).

dq stocke ses données dans `~/.local/share/dq`. Pour utiliser un autre répertoire, passez `--data` ou définissez `DQ_DATA`.

## Licence

dq est sous licence [MIT](../../LICENSE). La doc vient de [DevDocs](https://devdocs.io). Chaque docset garde sa propre licence et son attribution.

[Ouvrir une issue](https://github.com/mikekosulin/dq/issues/new/choose) · [Signaler une vulnérabilité](../../SECURITY.md) · [Contribuer](../../CONTRIBUTING.md) · [Politique IA](../../AI_POLICY.md)
