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
- **i18n**: all user-facing strings live in `crates/grit-rs-core/locales/en.ftl` and
  `crates/grit-rs-core/locales/fr.ftl` (keys must stay in parity — there is a test for that).
  Locale resolution: `--lang` / `GRIT_LANG` > meta `lang` > `LC_ALL` /
  `LC_MESSAGES` / `LANG` > `en`. Never hardcode user-facing text in code.
- **Storage**: SQLite, schema v2 (`node_uid`, `meta`); migrations in
  `crates/grit-rs-core/src/store.rs`. Keep the DB interop-compatible with upstream Go
  (interop tests exist) — no breaking schema change without a migration.
- **TUI tests** use ratatui's `TestBackend`. Hidden command `grit-rs dump-frame`
  prints a demo ANSI frame; the README screenshot pipeline is documented in
  `docs/development.md`.

## Layout

Workspace Cargo (résolution 3, édition 2024, MSRV 1.89) :

```
crates/
├── grit-rs-core/   — domaine + persistance, publié sur crates.io :
│   model.rs (graphe multitree), store.rs (SQLite), app.rs (logique métier),
│   text.rs, graphviz.rs, ical.rs, i18n.rs, plugin.rs (traits CliPlugin / UiPlugin),
│   locales/ (en.ftl, fr.ftl)
├── grit-rs-tui/    — interface ratatui : lib.rs (run), state.rs, theme.rs,
│   plugin.rs (TuiUiPlugin + TuiCliPlugin), render/ découpé par panneau
│   (tree, graph, stat, dashboard, calendar, agenda, footer, overlays, settings, help)
└── grit-rs-cli/    — plugins CLI : plugins/core.rs (commandes historiques),
    plugins/ical.rs (interop iCal)
src/
├── main.rs      — racine de composition : enregistre les plugins et dispatch
└── lib.rs       — shim de compatibilité (réexporte grit_rs_core / grit_rs_tui / grit_rs_cli)
tests/cli.rs     — tests end-to-end CLI (assert_cmd)
```

Le binaire publié reste `grit-rs`, avec les librairies `grit-rs-core` /
`grit-rs-tui` / `grit-rs-cli` (les noms nus `grit-core` / `grit-cli` sont pris
sur crates.io). `cargo publish` exige une `version` sur toute dépendance path
et publie dans l'ordre des dépendances (core → plugins → binaire). Pour ajouter
une commande CLI :
implémenter `CliPlugin` dans `grit-rs-cli` (ou un nouveau crate) et l'enregistrer
dans `src/main.rs`. Docs in `docs/` (English) ; `README.fr.md` is the French README.
