---
type: guide
status: active
area: build
tags:
  - context
  - release
---

# Deployment and releases

How a release is cut and what CI expects. Platform build steps: [[windows-build]], [[linux-build]], [[linux-deb]]. Asset rules: [[constraints]].

## Commands

```sh
./build-dev.ps1 | ./build-stable.ps1    # Windows installer (pwsh 7), suffixed copy in target/
./release-stable.ps1                    # stable Windows installer renamed to its release asset name in dist/
./build-dev.sh  | ./build-stable.sh     # Linux tarball, suffixed copy in target/release/
script/bundle-deb --channel stable      # .deb
script/changelog-section <version>      # prints the changelog entry CI will use
```

## Standard workflow

1. Bump `version` in `crates/woho/Cargo.toml`.
2. Add a section for that version to `.github/release/CHANGELOG.md`. Draft user-facing notes live in `release-notes-next.md`.
3. Push tag `v<version>` (the user pushes, never an agent).
4. `release.yml`:
   - `check_version`: tag must equal `v` + crate version; `script/changelog-section` must find entries.
   - `bundle_mac` (macos-15), `bundle_linux` (matrix), `bundle_windows` (windows-2022): pass `-r` / `--remote-server` / `-RemoteServer` and upload `target/woho-remote-server-<os>-<arch>.gz` (`if-no-files-found: error`).
   - `release`: body = `.github/release/body.md` + changelog section + compare link; `.dSYM.zip` dropped; all artifacts attached.

## Validation steps

- Asset names must match the auto-updater: `Woho-<arch>.dmg`, `woho-linux-<arch>.tar.gz`, `Woho-<arch>.exe`, `woho-remote-server-<os>-<arch>.gz`. Local wrapper outputs carry `-dev`/`-stable` (Windows stable also `-<version>`): rename before attaching manually.
- Syntax-check bundle scripts without building ([[windows-build]]).

## Common pitfalls

- `remote_server` is built only on request (since 2026-11-25); dropping the flag in CI fails the upload.
- `bundle-deb` disables the built-in updater; never package a plain `bundle-linux` tarball with `--skip-build` ([[linux-deb]]).
- macOS builds are unsigned; the Windows installer is not code-signed (`docs/INSTALL.md`).
