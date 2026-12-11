# Releasing grit-rs

How versions are numbered and how a release is published.

## Versioning scheme — strict semver (since v2.5.6)

Tags are `vMAJOR.MINOR.PATCH` and versions live in `Cargo.toml` (+ `Cargo.lock`).

| Change type                                                              | Bump  | Example         |
|--------------------------------------------------------------------------|-------|-----------------|
| Breaking change (CLI, DB schema, output format)                          | MAJOR | v2.5.6 → v3.0.0 |
| New user-visible feature (TUI view, command, option), backward compatible | MINOR | v2.5.6 → v2.6.0 |
| Bug fix, or fix of user-facing text (`--help`, error messages)           | PATCH | v2.5.6 → v2.5.7 |
| Pure doc files (`README*`, `docs/`), code comments, internal refactor, dependency bumps with no behavior change | none | no release |

Notes:

- The bump is **per release, not per commit**: a release containing at least
  one feature is a MINOR bump, even if it also contains fixes. Current
  example: `dev` holds a TUI feature (`a287fd8`, boxed calendar days) plus a
  `--help` text cleanup (`2414a2a`, patch-level) — the next release is
  **v2.6.0** because of the feature.
- `--help` text is *not* a doc file: it comes from clap doc comments compiled
  into the binary, so changing it changes observable program output and
  counts as a user-facing change (PATCH at minimum). Editing `README.md` or
  `docs/` does not.
- History up to **v2.5.6** is kept as-is: PATCH was used as a plain release
  counter within a line (e.g. v2.0.0 → v2.5.0 → v2.5.6). From the **next**
  release onward the rules above apply strictly.
- Pre-release suffixes (`v2.6.0-rc.1`) are allowed by semver, but remember
  **every pushed `v*` tag triggers a full release** (see below) — don't push
  an `-rc` tag unless you want it published, or mark the GitHub release as
  pre-release afterwards.
- `Cargo.toml` and the regenerated `Cargo.lock` must be bumped in the **same
  commit** (CI runs `cargo package --list`, which fails if `Cargo.lock` is
  missing/stale).

## Releases are on demand

No tag per merge. A release is published only when you decide to:

1. **Merge `dev` → `master`** via a PR (branch `master` is protected) and wait
   for CI to be green (`ci.yml`: fmt, clippy `-D warnings`, tests, build).
2. **Bump the version** on `dev` (or in the PR): edit `version` in
   `Cargo.toml`, run `cargo build` to regenerate `Cargo.lock`, commit both
   as `chore(release): bump X.Y.Z`.
3. **Merge the PR**, then **tag the merge commit** on `master`:
   ```sh
   git tag -a vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z        # pushes the tag only
   ```
4. The `v*` tag triggers `.github/workflows/release.yml`:
   build for x86_64/aarch64 Linux + x86_64 Windows + macOS, GitHub release
   with the archives (README + LICENSE), system packages — `.deb`/`.rpm`
   (amd64 + arm64, via `nfpm` and `packaging/nfpm.yaml`) and `.msi` (x86_64, via WiX v3 + `packaging/grit-rs.wxs`,
   unsigned) — and `cargo publish` to crates.io (workspace, dependency order:
   `grit-rs-core` → `grit-rs-cli` / `grit-rs-tui` → `grit-rs`) when the
   `CRATES_IO_TOKEN` secret is set.

## Rules of thumb

- One tag = one release = one version bump. Never reuse or move a tag.
- crates.io rejects an already-published version: always bump before tagging.
- crates.io names: libraries are published as `grit-rs-core` / `grit-rs-tui` /
  `grit-rs-cli` — the bare names `grit-core` / `grit-cli` are taken by other
  crates. Path dependencies must always carry a `version` (`cargo publish`
  fails manifest verification otherwise) and are published before their
  dependents.
- If a release turns out broken: publish a PATCH fix as a new release
  (`cargo yank --vers X.Y.Z` on crates.io if needed), don't retag.

## See also

- [Development: build, tests, architecture](docs/development.md)
- [GitHub releases](https://github.com/Ciriol/grit-rs/releases)
