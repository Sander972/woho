---
type: state
status: active
area: repo
tags:
  - context
---

# Current state

As of 2026-12-02. Version 1.5.1 (`crates/woho/Cargo.toml`), local channel `dev` (`crates/woho/RELEASE_CHANNEL`). Update this file when focus changes.

## Current focus

- First Woho release (1.5.1) after the Wu→Woho rename ([[ADR-001-woho-hard-fork]]). Draft notes: `release-notes-next.md`.

## In progress

- Claude VS Code parity: all 50 tasks committed (2026-11-27). Open: Task 50 Steps 2-3, a side-by-side walkthrough of the Parity Matrix (end of `docs/superpowers/plans/2026-11-25-claude-vscode-parity.md`) vs VS Code, plus ~40 manual GUI checks. Checklist: `context/archive/claude-parity_hand-off.md` ("Manual GUI checks still to run").
- Not verified against the real CLI/account: autosave pre-tool hook, Remote Control on/off, cloud Web tab, whether a one-off `control_once --resume` appends to a chat's transcript, orphaned `claude.exe` after exit on Windows.
- 71 deferred minor review findings: `grep "minor (deferred)" .superpowers/sdd/2026-11-25-claude-vscode-parity/progress.md` (git-ignored ledger).
- Dependency upgrade merged (`a852b1c`). Open: manual smoke test (Task 6 of `docs/superpowers/plans/2026-11-27-dep-upgrade-merge.md`); macOS/Linux only cross-checked. See [[dependency-upgrades]].
- Remote Tunnel (GitHub sign-in machine list over iroh relays): spec `docs/superpowers/specs/2026-11-25-remote-tunnel-design.md` is "draft, awaiting approval"; plan `docs/superpowers/plans/2026-11-25-remote-tunnel.md`. No code yet.

## Blockers

- Pre-existing clippy and test failures, see [[known-issues]] ("Pre-existing failures").

## Recently decided

- 2026-12-22: the Claude model picker lists only model names with their version: the CLI's "Default (recommended)" row takes its model's name and bare aliases from the user's settings are left out ([[claude-composer-and-transcript]], "Model list"). Commits `0ad5901b`, `c4081267`; dev app not run.
- 2026-12-15: chat box controls redesign, modeled on the Claude VS Code extension: one compact model menu, and `agent_chat.composer_controls` puts effort, Ultracode, fast mode, model options and permission mode either in the menu or as their own button in the chat box row; `agent_chat.model_picker` and the big effort slider are gone. Ultracode is a model option and Ultrathink left the picker ([[ADR-006-ultracode-option-no-ultrathink]], [[claude-composer-and-transcript]]). Commits `5ec3ecd3`, `f5374798`; the user checked the UI in the dev app.
- 2026-12-14: Git Panel detects repos inside gitignored folders and shows fixed-position status slots per repo; no VS Code-style stacked panel ([[git-nested-repositories]]). Committed 2026-12-15 (`408c6d62`…`b0a113b1`); the working tree still moves its `gitignored_repository_depth` lines in `default.json` and zh-CN `settings_ui.json` (uncommitted).
- 2026-12-15: after a `/code-review`, detection is limited by the new `gitignored_repository_depth` setting (default 2 = root + 1 level, with a warning about raising it), respects disabled scanning, and catches `git init` in an existing ignored folder ([[git-nested-repositories]]). Committed with the entry above; dev app not run.

- 2026-12-01: hard fork renamed to Woho ([[ADR-001-woho-hard-fork]]).
- 2026-12-01: prompt suggestions off by default; thinking picker no longer overrides `alwaysThinkingEnabled` ([[ADR-002-claude-token-defaults]]).
- 2026-11-26: plugin drawing announces `surface: "vscode"`, temporary ([[ADR-004-plugin-surface-vscode]]).
- 2026-11-25: `remote_server` built only on request ([[deployment]]).

## Next likely tasks

- Fix pre-existing clippy lints and the stale zh-CN "Wu" key ([[known-issues]]).
- Replace Wu branding in app icon, logo, `docs/screenshot.png` (TODO in [[ADR-001-woho-hard-fork]]).
- Parity walkthrough and manual checks above.

## Related files

- History: `context/archive/` (parity hand-off and session report, dependency-upgrade hand-off).
