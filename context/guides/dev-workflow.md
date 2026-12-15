---
type: guide
status: active
area: repo
tags:
  - context
  - workflow
---

# Dev workflow

How changes are made, checked and committed in this repo. Hard rules: [[constraints]]. Build details: [[windows-build]], [[linux-build]].

## Commands

Core commands (check, test, clippy, rustfmt, run, trim) are in `CLAUDE.md`. Extra:

```sh
cargo run -p woho -- --user-data-dir <dir>  # dev app next to an installed Woho
```

## Standard workflow

1. Work on `main`.
2. Run focused tests for touched code ([[testing]]).
3. Run a non-test `cargo check` of touched crates: test builds enable test-only features, so a passing test run can hide a broken normal build (happened in parity Task 40).
4. After UI changes, run the dev app so the user can see them. For a UI redesign, the user wants an interactive HTML mockup first (`docs/superpowers/specs/<date>-<topic>-mockup.html`), refined over several rounds and approved, before any code changes (2026-12-15, chat box controls).
5. Commit locally by explicit pathspec when other uncommitted work is in the tree: `git commit -m "<subject>" -- <paths>`. Never push, amend or rebase.
   - When one file mixes your hunks with someone else's uncommitted hunks (no `git add -p` in the agent shell): `git diff <file> > p.patch`, drop the foreign `@@` hunks (e.g. with a short Python split on `^@@ `), `git apply --cached --recount p.patch`, then `git add` your other paths and commit without a pathspec. Worked 2026-12-03 for `chat_view.rs`.

## Dev app next to the installed Woho

- Without `--user-data-dir`, the dev build hands off to the running installed Woho and exits (single-instance mutex per data dir).
- To test on real data: seed `<dir>` with a copy of `%LOCALAPPDATA%\Woho` and `%APPDATA%\Woho` as `<dir>\config`; copy `db\0-stable` over `db\0-dev` to test migrations.

## Pull requests (when an agent opens one)

- Title: imperative, capitalized, no `fix:`/`feat:` prefix, no trailing period; optional crate prefix (`git_ui: Add history view`).
- Body ends with:

```
Release Notes:

- N/A
```

  Use `- Added ...` / `- Fixed ...` / `- Improved ...` for user-facing changes.
- Non-obvious patterns found during a session go under a "Suggested rules additions" heading in the PR, not into rules files directly.

## Rules hygiene

- New rules must be non-obvious, repeatedly encountered and actionable. Rules are traps to avoid, not maps; architecture goes in `context/`, not `CLAUDE.md`.
- Rules come from validated patterns in a dedicated commit with the why.

## Checking Claude Code CLI behavior

- The CLI is one bundled binary; its settings keys, slash command replies and SDK field docs are readable text. Grep it before assuming how a feature works: `grep -a -o -E ".{0,200}<keyword>.{0,200}" ~/.local/bin/claude.exe | sort -u | head`. Used 2026-12-15 to learn that `ultracode` is separate from effort and `ultrathink` is a typed prompt word ([[ADR-006-ultracode-option-no-ultrathink]]).

## Common pitfalls

- `cargo fmt -p` rewrites unrelated files ([[constraints]]).
- Disk full on E: ([[known-issues]]).
- Debug exe locked while running: close the dev window before rebuilding ([[windows-build]]).
