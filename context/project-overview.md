---
type: overview
status: active
area: repo
tags:
  - context
---

# Project overview

Woho: native Rust code editor (GPUI, GPU-rendered) with coding agents built in. Hard fork of dstrml/wu, itself a Zed fork ([[ADR-001-woho-hard-fork]]). Maintained by Sander972 at https://github.com/Sander972/woho.

## Goals

- Native and fast: no Electron or webviews.
- Lower memory than VS Code and Zed (`docs/memory-benchmark.md`).
- Agent Chat: Claude Code, Codex, OpenCode, Antigravity through the user's installed, signed-in CLIs. No API keys, no Woho account ([[ADR-003-claude-via-user-cli]]).
- Claude Code chat at parity with the official VS Code extension ([[current-state]]).
- Private: no account, telemetry or crash reporting.

## Non-goals

Removed vs Zed (settings for them have no effect), per `docs/README.md`:

- Collaboration (channels, calls, screen sharing, shared projects).
- Vim and Helix modes.
- Dev containers (TODO: a `dev_container` crate still exists, see [[ADR-001-woho-hard-fork]]).
- REPL and journal.

## Main user flows

- Edit code: Zed editor core; Zed docs apply to settings, keys, languages, extensions, tasks, debugging, remote dev.
- Agent Chat from the activity bar: `/` commands, `@` mentions, `$` skills, queued messages, dictation, model picker. Claude details: `context/features/claude-*.md`.
- Extensions from the Zed extension registry, unchanged.
- Auto-update from GitHub releases of Sander972/woho ([[deployment]]).

## Repo map

- `crates/woho/`: app binary (`main.rs`), `RELEASE_CHANNEL`, `build.rs`, resources (icons, Windows installer `resources/windows/`).
- `crates/agent_chat/`: Agent Chat UI. `crates/agent_harness/`: agent CLI processes and protocols. See [[architecture]].
- `crates/gpui*`: UI framework ([[gpui]]).
- `assets/locales/zh-CN/`: Chinese UI translations ([[constraints]]).
- `script/`: bundle, lint, install scripts. `build-{dev,stable}.{ps1,sh}`: local bundle wrappers.
- `docs/`: user-facing docs (`README.md`, `INSTALL.md`, `memory-benchmark.md`, `claude-token-usage.md`) and superpowers specs/plans (`docs/superpowers/`).
- `context/`: this knowledge base.
- `.github/workflows/release.yml`: tag-triggered release.

## External dependencies

- User-installed agent CLIs (`claude`, `codex`, `opencode`, Antigravity).
- Zed extension registry.
- GitHub releases (auto-update, `script/install.sh` served from raw.githubusercontent).
- Rust 1.97.1 (`rust-toolchain.toml`). Inno Setup 6 for the Windows installer.

## Canonical docs

- Session rules: `CLAUDE.md`. State: [[current-state]]. Design: [[architecture]]. Rules: [[constraints]]. Pitfalls: [[known-issues]]. Terms: [[glossary]].
