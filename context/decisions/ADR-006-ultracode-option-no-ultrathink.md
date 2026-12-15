---
type: decision
status: accepted
area: agent_harness
tags: [claude, effort, ultracode, ultrathink, picker]
---

# ADR-006: Ultracode is a Claude model option; Ultrathink is not a picker level

Decided 2026-12-15 while redesigning the chat box controls ([[claude-composer-and-transcript]]). Commits `5ec3ecd3` (harness), `f5374798` (UI).

## Context

- Before: `ReasoningLevel::Ultracode` and `ReasoningLevel::Ultrathink` were effort steps. Ultracode sent `--effort xhigh` plus the `ultracode: true` flag setting; Ultrathink sent no effort and prefixed every prompt with `Ultrathink:\n`.
- Checked against Claude Code 2.1.347 by grepping the CLI bundle (`grep -a -o -E ".{0,200}ultracode.{0,200}" ~/.local/bin/claude.exe`): Ultracode is "standing dynamic-workflow orchestration at any effort level", a separate `ultracode` settings key (`/effort ultracode off` replies "Effort stays …"). Ultrathink is a word the user types in a prompt that raises that one turn to xhigh; the SDK message must carry `ultrathink_typed: true`, and the CLI says only the user may type it.

## Decision

- Ultracode is an on/off model option `view::ULTRACODE_OPTION` (`"ultracode"`) on the Claude models that offered the step (Fable 5.1, Fable 5, Opus 5.5, Opus 4.8, settings-file models, discovered models with xhigh). `flag_settings` sends `ultracode: true` next to the chosen `--effort`.
- Ultrathink is removed from every ladder and `apply_ultrathink` is gone. Typing "ultrathink" in a prompt still reaches the CLI as text.
- Old saved settings: `#[serde(alias = "ultracode", alias = "ultrathink")]` on `ReasoningLevel::XHigh`, so such chats load at X-High with Ultracode off.

## Consequences

- The UI shows Ultracode as a switch (menu or composer row), independent of effort.
- TODO: the CLI reports `ultracodeAvailable` ("Hosts should offer an Ultracode control only while this is true"); woho still decides from its catalog. Changing Ultracode restarts the Claude process instead of using `apply_flag_settings`, which the CLI allows for `effortLevel` and `ultracode`.
