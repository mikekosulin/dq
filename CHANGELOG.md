# Changelog

Versions follow [Semantic Versioning](https://semver.org). Before 1.0 a minor version may break things; each break is listed under **Breaking** with what to do instead.

## Unreleased

The first prerelease steps: the idea is being tried out.

### Added

- `dq import <slug> <dir>`: imports a DevDocs docset from its `index.json` and `db.json`, as Markdown pages split into sections.
- `dq search`: symbol lookup (exact, prefix, segment, substring, fuzzy) and full-text search (BM25 via tantivy), optionally limited to docsets with `-d`.
- `dq list`: installed docsets.
- `ddq`: the same program, for systems where `dq` is taken.
- A `SearchBackend` interface with a shared test suite, so other search engines can be plugged in.
