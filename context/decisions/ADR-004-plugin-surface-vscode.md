---
type: decision
status: accepted
area: agent_chat
tags:
  - context
  - claude
  - plugins
---

# ADR-004: Plugin drawing announces `surface: "vscode"` (temporary)

## Status

Accepted as temporary by the user, 2026-11-26 ("present wu as vs for now"). Revisit when the CLI accepts a Woho surface.

## Context

- Claude Code plugin drawing needs the client to announce a surface. Parity Task 46's probe showed the CLI accepts only `desktop`, `mobile` or `vscode`.

## Decision

- `SURFACE = "vscode"`, a single constant in `crates/agent_chat/src/chat_view/plugin_ui.rs`.
- `CLAUDE_CODE_ENTRYPOINT` is not set; nothing else presents Woho as the VS Code extension.

## Consequences

- Plugins see Woho as VS Code and may draw VS Code-specific UI.
- Changing it later is a one-line edit.

## Alternatives considered

- `desktop` / `mobile`: accepted values, not chosen. TODO: rationale not recorded.

## Related files

- [[claude-plugin-drawing]], [[ADR-003-claude-via-user-cli]].
