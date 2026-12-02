---
type: decision
status: accepted
area: agent_harness
tags:
  - context
  - claude
---

# ADR-003: Agent Chat runs the user's own agent CLIs

## Status

Accepted. Date not recorded (predates the fork; TODO if known). Documented 2026-12-02 from `docs/README.md` and `docs/claude-token-usage.md`.

## Context

- Woho ships Agent Chat for Claude Code, Codex, OpenCode and Antigravity, with no Woho account and no API keys.

## Decision

- Spawn the CLI the user already installed and signed into. Claude: headless `claude --print --input-format stream-json --output-format stream-json` (`build_command`, `crates/agent_harness/src/claude.rs`), the same mode the VS Code extension uses.
- Add no system prompt and do not restrict `--setting-sources`: the user's `settings.json`, CLAUDE.md, plugins, MCP servers and hooks load as in the terminal.
- Only extra message text: `<ide_opened_file>` / `<ide_selection>`, sent when changed, switchable with `attach_open_file` / `attach_selection`.

## Consequences

- Same per-call token cost as the CLI and VS Code ([[claude-token-usage]]); Woho defaults that add calls are avoided ([[ADR-002-claude-token-defaults]]).
- Woho is bound to the CLI's protocol and its accepted values ([[ADR-004-plugin-surface-vscode]]).
- Transcripts carry `entrypoint: sdk-cli`.

## Alternatives considered

- TODO: not recorded.

## Related files

- [[architecture]], [[claude-ide-server]], [[claude-editor-context]].
