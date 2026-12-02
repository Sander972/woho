---
type: guide
status: active
area: build
tags:
  - context
  - dependencies
---

# Dependency upgrades

What is pinned, blocked or risky, and how to trial bumps. Source: the 2026-11-25/26 upgrade (merged in `a852b1c`), full record in `context/archive/dep-upgrade_hand-off.md`.

## Commands

```sh
cargo update --dry-run --verbose              # compatible + major updates
cargo update -p <crate> --precise <version>   # hold one crate back
cargo check --workspace --all-targets
./script/clippy                               # --deny warnings: deprecations count as failures
```

## Standard workflow

- One commit per bump, or per group that must move together.
- Verify each bump on its user crates: `cargo check --all-targets`, clippy, and their tests.
- Deprecation warnings fail clippy, so "compiles" is not "no code change needed" (e.g. `time`, `criterion`, `cocoa`).
- macOS/Linux-only crates: zig cross-target `cargo check` is not a real build; CI on those platforms is still needed.

## Pinned on purpose

- `ort = "=2.0.0-rc.13"`, `parakeet-rs = "=0.3.8"`, `rubato = "=0.16.2"` (`crates/dictation/Cargo.toml`).
- `taffy = "=0.13.0"` (`crates/gpui/Cargo.toml`).
- `cocoa = "=0.26.0"`: 0.26.1 deprecates `cocoa::appkit`/`quartzcore` (~11 files), fails clippy.
- `zed_extension_api` 0.1.0, `wit-bindgen` 0.41: tied to the extension ABI.

## Blocked

- core-graphics/core-text: `zed-font-kit` git fork is on core-graphics 0.24.
- x11rb: `zed-xim` git fork is on x11rb 0.13.
- windows-core/windows-registry 0.100: `windows` 0.62 needs windows-core 0.62.
- `etw_tracing` stays on windows 0.61 (`wprcontrol` git dep).

## Known risks after the upgrade

- libsqlite3-sys 0.40 bundles newer SQLite: test existing user databases.
- resvg/usvg 0.50: SVG icons and Mermaid diagrams may render differently.
- wgpu 30: 2 `gpui_wgpu` atlas tests crash on the Intel UHD 630 Windows Vulkan driver (fine on NVIDIA, DX12; Windows Woho doesn't use wgpu).
- oo7 0.7: duplicate ashpd (0.13/0.14) and zbus (5/6) on Linux; bumping workspace ashpd to 0.14 removes one pair.
- `extension_cli` still pulls wasmtime 48 via tree-sitter's `wasm` feature; `woho` links only 51.
- `sql!` macro now needs a space before `?` (sqlformat 0.5 mis-parsed `=?1`).
- Not covered: the 31 git-pinned deps in `Cargo.toml`.

## Manual smoke test (open)

Restored workspaces and databases; window resize/snap/maximize, IME, clipboard; SVG icons and Mermaid; editor hover; dictation and mic selection; registry extensions incl. LSP and slash commands; terminal; Narrator/NVDA; RPC auth against an older peer.
