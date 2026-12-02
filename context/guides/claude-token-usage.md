---
type: guide
area: agent_chat
tags: [claude, tokens, usage, rtk]
---

# Comparing Claude token usage across Woho, CLI and VS Code

How to check whether Woho makes Claude use more tokens, plus the 2026-12-01 result.

## Method

- Transcripts: `~/.claude/projects/*/*.jsonl`. Each line has `entrypoint`: `sdk-cli` = Woho (headless `claude --print --input-format stream-json`; any other SDK-based tool also lands here), `cli` = terminal, `claude-vscode` = official extension.
- For `type: assistant` lines, dedupe by `message.id` (streamed messages repeat), then sum `message.usage`: `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens`, `output_tokens`; `usage.speed` shows fast mode, `message.model` the model.
- Hooks: `type: attachment` lines with `attachment.hookEvent` (`SessionStart`, `PreToolUse`) show which hooks ran.
- Not in transcripts: prompt-suggestion calls and other side calls. Compare the 5-hour usage meter for those.

## Result (last 400 sessions, 2026-12-01)

| per API call | Woho (`sdk-cli`) | CLI | VS Code |
|---|---|---|---|
| Cache read | 137k | 311k | 155k |
| Cache write | 4.2k | 3.9k | 5.0k |
| Output | 736 | 682 | 858 |
| Calls per prompt | 9.9 | 8.0 | 9.5 |
| First-call context (median) | 45k | 50k | 58k |

- No per-call inflation. Woho launches the user's `claude` binary without `--setting-sources`, so `~/.claude/settings.json`, CLAUDE.md, plugins and hooks load. The RTK `PreToolUse` hook (`rtk hook claude`) runs; SessionStart hooks run ~3 times per session, not per turn.
- Higher totals came from more Woho use (≈923M tokens vs 673M VS Code, 400M CLI, mostly Opus 5.5, no fast mode).
- Two settings changed as a result: prompt suggestions off by default ([[claude-composer-and-transcript]]) and the thinking picker no longer overriding `alwaysThinkingEnabled` ([[claude-dialogs-and-commands]]). Decision: [[ADR-002-claude-token-defaults]].
- TODO: cost of one prompt-suggestion call not measured.
