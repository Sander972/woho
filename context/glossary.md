---
type: glossary
status: active
area: repo
tags:
  - context
---

# Glossary

- **Woho**: this project. Lowercase `woho` = binary, CLI, crate, package, `woho://` links.
- **Wu**: the predecessor (dstrml/wu, "wu wei"). Old name still in history, plans and the upstream remote. [[ADR-001-woho-hard-fork]]
- **Zed**: upstream of Wu; source of the editor core and many `ZED_*` env vars.
- **upstream**: dstrml/wu. Remote removed; re-add to merge fixes. [[upstream-sync]]
- **Agent Chat**: the built-in agent UI (`crates/agent_chat`).
- **harness**: `crates/agent_harness`, which runs agent CLIs.
- **Claude parity**: the 2026-11 work matching the official Claude Code VS Code extension. [[current-state]]
- **Parity Matrix**: table at the end of the parity plan, used for the final walkthrough.
- **`sdk-cli`**: `entrypoint` value of Woho's Claude transcripts (headless CLI). [[claude-token-usage]]
- **control request**: request/response message to the CLI over stream-json (`mcp_status`, `get_settings`, ...).
- **fake CLI**: scripted stand-in for `claude` used by tests (`crates/agent_harness/tests/fixtures/fake-claude.sh`). [[testing]]
- **`HIDDEN_COMMANDS`**: CLI slash commands hidden from the menu; must contain every native `AppCommand` name. [[claude-dialogs-and-commands]]
- **plugin drawing / mods**: Claude Code plugins rendering UI in the chat. [[claude-plugin-drawing]]
- **surface**: what Woho announces itself as to plugin drawing (`vscode`). [[ADR-004-plugin-surface-vscode]]
- **IDE server**: WebSocket + lock file letting terminal `claude` connect to Woho. [[claude-ide-server]]
- **checkpoint / rewind / fork**: per-message file snapshots and chat branching. [[claude-checkpoints]]
- **channel**: release channel `dev` or `stable`, compiled in via `ZED_RELEASE_CHANNEL`. [[linux-build]]
- **`remote_server`**: server binary for remote/WSL projects; opt-in in bundle scripts. [[deployment]]
- **bundle**: `script/bundle-*` packaging (dmg, tarball, `.deb`, Inno Setup exe).
- **`cargo trim`**: user's cargo alias for `cargo sweep --maxsize 25GB`. [[known-issues]]
- **zh-CN**: Simplified Chinese strings under `assets/locales/zh-CN/`; `t!`/`n!`/`tc!` macros. [[constraints]]
- **ledger**: git-ignored `.superpowers/sdd/<plan>/progress.md` record of a subagent-driven plan run.
- **superpowers**: the agent skill set whose specs/plans live in `docs/superpowers/`.
