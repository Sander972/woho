# Woho

Native Rust code editor with built-in coding agents (Claude Code, Codex, OpenCode, Antigravity via the user's own CLIs). Hard fork of dstrml/wu, itself a Zed fork. Repo: Sander972/woho, remote `woho`.

## Stack

- Rust 1.97.1 (`rust-toolchain.toml`), GPUI UI framework, Zed editor core.
- App crate `crates/woho` (binary `woho`, version in its `Cargo.toml`, channel in `RELEASE_CHANNEL`).
- Agent Chat: `crates/agent_chat` (UI), `crates/agent_harness` (CLI processes and protocols).
- Dev machine: Windows (Git Bash, pwsh 7), Linux builds in WSL.

## Commands

```sh
cargo check -p <crate>            # non-test check, before every commit
cargo test -p <crate> --lib       # focused tests only
./script/clippy -p <crate>        # never plain `cargo clippy`
rustfmt --edition 2024 <file>     # never `cargo fmt -p` (reformats unrelated files)
cargo run -p woho                 # dev app
cargo trim                        # when drive E: fills up
```

## Rules

- Git: commit locally on `main`, by pathspec when other work is uncommitted. Never push, amend or rebase.
- Run a non-test `cargo check` before committing: tests enable test-only features and hide normal-build breaks.
- New user-facing strings need zh-CN text in `assets/locales/zh-CN/`, key-sorted, no stale keys. Tests enforce it: [[constraints]].
- Keep the Zed / dstrml (Farshed) copyright and credit lines; add Sander972 next to them.
- After UI changes, run the dev app so the user can see them ([[windows-build]]).
- Pre-existing clippy/test failures exist: check [[known-issues]] before chasing a failure.

## Rust code

- Correctness and clarity first. Comments only for non-obvious "why".
- No `unwrap()` or panicking indexing; propagate with `?`.
- Never `let _ =` on fallible calls: `?`, `.log_err()`, or explicit `match`. Surface async errors to the UI.
- No `mod.rs`; new crates set `[lib] path = "<name>.rs"`.
- Prefer existing files; no creative additions; full-word names.
- Shadow clones into async blocks: `executor.spawn({ let task_ran = task_ran.clone(); async move { ... } })`.

## Read for deeper context

- GPUI code (entities, `cx`, tasks, elements, actions): [[gpui]]
- What's in progress, open checks: [[current-state]]
- Crate map and Agent Chat flow: [[architecture]], [[project-overview]]
- Enforced rules (zh-CN, formatting, CI, credits): [[constraints]]
- Pitfalls and pre-existing failures: [[known-issues]]
- Workflow, PRs, rules hygiene: [[dev-workflow]]; tests and GPUI timers: [[testing]]
- Builds: [[windows-build]], [[linux-build]], [[linux-deb]]; releases: [[deployment]]; deps: [[dependency-upgrades]]; upstream merges: [[upstream-sync]]
- Claude features: `context/features/claude-*.md`; other features: `context/features/`
- Decisions: `context/decisions/ADR-*.md`; terms: [[glossary]]

Notes live in `context/` (`guides/`, `features/`, `decisions/`, `archive/`); a `[[note]]` link means `context/**/note.md`. User-facing docs: `docs/`. Agent plans/specs: `docs/superpowers/`.
