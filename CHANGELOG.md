# Changelog

All notable changes to this project are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
(see `RELEASING.md` for the release procedure).

## [Unreleased]

## [3.0.0] - 2026-12-13

### Breaking

- `grit-rs-tui` no longer exposes `anyhow` in its public API: `grit_rs_tui::run`
  now returns `Result<(), grit_rs_core::plugin::PluginError>` (thiserror), like
  the rest of the published libraries. `anyhow` remains only in the `grit-rs`
  binary, at the application boundary. The `anyhow` dependency was removed from
  `grit-rs-tui` and `grit-rs-cli`.

## [2.8.0] - 2026-12-13

### Added

- `grit-rs gtui all` now lays out roots in **two columns**: non-date roots on
  the left, date nodes on the right in chronological order from the bottom up
  (newest at the top).

## [2.7.1] - 2026-12-13

### Fixed

- `grit-rs gtui` export no longer fails in graph-tui with "the text does not
  fit the box" on long task names: boxes auto-widen (up to 60 columns) and long
  labels word-wrap on up to 3 lines.

## [2.7.0] - 2026-12-17

### Added

- `grit-rs dot all` / `grit-rs gtui all`: whole-database exports (DOT and
  graph-tui native `.gtui` v11) for use with graph-tui.
- TUI mods (dashboard/graph settings) and tabbed header.

### Fixed

- CI `deny` job compatible with cargo-deny 0.22.

[Unreleased]: https://github.com/Ciriol/grit-rs/compare/v3.0.0...HEAD
[3.0.0]: https://github.com/Ciriol/grit-rs/compare/v2.8.0...v3.0.0
[2.8.0]: https://github.com/Ciriol/grit-rs/compare/v2.7.1...v2.8.0
[2.7.1]: https://github.com/Ciriol/grit-rs/compare/v2.7.0...v2.7.1
[2.7.0]: https://github.com/Ciriol/grit-rs/compare/v2.6.1...v2.7.0
