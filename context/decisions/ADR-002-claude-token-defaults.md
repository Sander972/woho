---
type: decision
status: accepted
area: agent_chat
tags: [claude, tokens, thinking, prompt-suggestions]
---

# ADR-002: Claude chats don't add hidden token costs by default

Decided 2026-12-01, after the user saw higher Claude usage in Woho than in the CLI or VS Code. Measurement: [[claude-token-usage]].

## Decision

- `prompt_suggestions` defaults to `false`. Each suggestion is an extra model call that the transcripts don't record. Users can still turn it on.
- An untouched Thinking picker sends no thinking flag, so Claude Code's own `alwaysThinkingEnabled` applies (user, project and managed layers). Only an explicit On/Off in the picker overrides it. Details: [[claude-dialogs-and-commands]].
- Rejected: keeping "Thinking on unless picked off". It silently overrode the user's `alwaysThinkingEnabled: false`.

## Consequences

- The picker's default display reads only the user settings file, so a project-level `alwaysThinkingEnabled` can make the picker show the wrong state. The launch is still correct.
- Committed in `f9f56f9f` (prompt suggestions) and `0b4bdd71` (thinking); user-facing notes in `release-notes-next.md` and `docs/claude-token-usage.md`.
