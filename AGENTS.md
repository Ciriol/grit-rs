# AGENTS.md — grit-rs

Rust reimplementation of [climech/grit](https://github.com/climech/grit): a
multitree-based personal task manager with a ratatui TUI and a CLI, backed by
SQLite (storage compatible with the Go original). See `README.md` and `docs/`.

## Hard rules

- **Toolchain**: edition **2024**, MSRV `rust-version = "1.89"` in `Cargo.toml`
  (floor imposed by rusqlite 0.43 / ratatui 0.30). Never lower the MSRV without
  `cargo +1.89.0 test --locked` passing locally.
- **Gates before any PR** (all must pass):
  `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` ·
  `cargo test` · `cargo +1.89.0 test --locked`
- **Commits**: [Conventional Commits v1.0.0](https://www.conventionalcommits.org/en/v1.0.0/)
  (`feat:`, `fix:`, `docs:`, `ci:`, `chore(release):`, …).
  `feat` → MINOR, `fix` → PATCH, `BREAKING CHANGE` → MAJOR.
- **Releases**: strict SemVer, on-demand, procedure in `RELEASING.md`
  (PR dev → master, bump `Cargo.toml` + `Cargo.lock` in the same commit,
  annotated tag `vX.Y.Z`, push the tag only). `master` is protected by a
  ruleset requiring the `test`, `msrv` and `audit` checks — always go through
  a PR from `dev`, never push to master directly.
- **i18n**: all user-facing strings live in `crates/grit-core/locales/en.ftl` and
  `crates/grit-core/locales/fr.ftl` (keys must stay in parity — there is a test for that).
  Locale resolution: `--lang` / `GRIT_LANG` > meta `lang` > `LC_ALL` /
  `LC_MESSAGES` / `LANG` > `en`. Never hardcode user-facing text in code.
- **Storage**: SQLite, schema v2 (`node_uid`, `meta`); migrations in
  `crates/grit-core/src/store.rs`. Keep the DB interop-compatible with upstream Go
  (interop tests exist) — no breaking schema change without a migration.
- **TUI tests** use ratatui's `TestBackend`. Hidden command `grit-rs dump-frame`
  prints a demo ANSI frame; the README screenshot pipeline is documented in
  `docs/development.md`.

## Layout

Workspace Cargo (résolution 3, édition 2024, MSRV 1.89) :

```
crates/
├── grit-core/   — domaine + persistance, interne (publish = false) :
│   model.rs (graphe multitree), store.rs (SQLite), app.rs (logique métier),
│   text.rs, graphviz.rs, ical.rs, i18n.rs, plugin.rs (traits CliPlugin / UiPlugin),
│   locales/ (en.ftl, fr.ftl)
├── grit-tui/    — interface ratatui : lib.rs (run), state.rs, theme.rs,
│   plugin.rs (TuiUiPlugin + TuiCliPlugin), render/ découpé par panneau
│   (tree, graph, stat, dashboard, calendar, agenda, footer, overlays, settings, help)
└── grit-cli/    — plugins CLI : plugins/core.rs (commandes historiques),
    plugins/ical.rs (interop iCal)
src/
├── main.rs      — racine de composition : enregistre les plugins et dispatch
└── lib.rs       — shim de compatibilité (réexporte grit_core / grit_tui / grit_cli)
tests/cli.rs     — tests end-to-end CLI (assert_cmd)
```

Le binaire publié reste `grit-rs` (unique). Pour ajouter une commande CLI :
implémenter `CliPlugin` dans `grit-cli` (ou un nouveau crate) et l'enregistrer
dans `src/main.rs`. Docs in `docs/` (English) ; `README.fr.md` is the French README.

## Session bookkeeping (project vault)

When working with Mistral Vibe, follow the `vault-projets` skill: the project
is tracked in the clin vault `~/Documents/Vaults-clin/grit-rs Vault/`
(see its `Index.md`). Record progress, dated decisions, research with sources
and test results there — notes in **French**, valid UTF-8, frontmatter with
`title` = filename, secrets redacted, notes at the vault root. Never put
Vibe/tooling notes in the project vault (they belong to the Vibe vault).
