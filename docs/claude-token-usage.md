# Claude Code token usage in Woho

Woho doesn't add tokens to Claude Code requests. A single request from a Woho chat costs about the same as one from the Claude Code CLI or the official VS Code extension. Two Woho defaults did add usage the CLI wouldn't have, and both have changed:

1. **Prompt suggestions** are now off by default.
2. **Thinking** no longer overrides your own Claude Code setting.

## How Woho runs Claude Code

Woho starts your installed `claude` binary in headless mode (`claude --print --input-format stream-json --output-format stream-json`), the same way the VS Code extension does. Code: `crates/agent_harness/src/claude.rs`, `build_command`.

- Woho adds no system prompt of its own and doesn't restrict `--setting-sources`. Claude Code loads your `settings.json`, `CLAUDE.md` files, plugins, MCP servers and hooks as usual.
- Hooks run as they do in the CLI. For example, a `PreToolUse` hook that rewrites or compresses shell commands (such as RTK's `rtk hook claude`) still applies, so Woho doesn't bypass it.
- The only extra text Woho attaches to a message is the open file and the editor selection (`<ide_opened_file>`, `<ide_selection>`). The VS Code extension attaches the same, and Woho attaches it only when it changed since the last message. You can turn both off with `attach_open_file` and `attach_selection`.
- Startup hooks (`SessionStart`) run about as often as in the CLI and the VS Code extension: a few times per session, not on every message.

## What used to add usage

### Prompt suggestions

With `prompt_suggestions` on, Claude Code makes one extra model call after each turn to suggest your next prompt. That call doesn't appear in the session transcript, so the transcripts undercount it.

- **Now:** off by default.
- **To turn it back on:** set `"prompt_suggestions": true` under `agent_chat` in your Woho settings.

### Thinking forced on

Before this change, a model picker you never touched counted as "Thinking on". Woho passed `alwaysThinkingEnabled: true` to Claude Code, which overrode a user's `alwaysThinkingEnabled: false` in `~/.claude/settings.json`. Turning thinking off in Claude Code had no effect in Woho.

- **Now, if you never touch the picker:** Woho sends no thinking flag, and Claude Code applies your own settings (user, project and managed).
- **If you pick On or Off:** your pick wins over those settings, at launch and mid-chat.
- **The picker's default** follows `alwaysThinkingEnabled` in your user settings file (`$CLAUDE_CONFIG_DIR/settings.json` or `~/.claude/settings.json`).
- **Limit:** a project-level `alwaysThinkingEnabled` can make the picker show the wrong state. The chat still uses the right setting.

Code: `thinking_choice` in `crates/agent_harness/src/claude.rs`, and `user_thinks_by_default` in `crates/agent_harness/src/claude/catalog.rs`.

## How to compare usage yourself

Claude Code writes one transcript per session to `~/.claude/projects/<project>/<session>.jsonl`. Every line has an `entrypoint` field that tells you where the session ran:

| `entrypoint` | Started from |
|---|---|
| `sdk-cli` | Woho, or any other tool that runs Claude Code headless |
| `cli` | The Claude Code CLI in a terminal |
| `claude-vscode` | The official VS Code extension |

To compare them:

1. Keep the `type: "assistant"` lines and drop repeats with the same `message.id`. A streamed reply is written more than once.
2. Sum `message.usage`: `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens` and `output_tokens`.
3. Divide by the number of API calls, or by the number of prompts you sent. Raw totals mostly show how much you used each tool.
4. Check `message.model` for the model and `message.usage.speed` for fast mode. Both change the cost a lot.
5. Check `type: "attachment"` lines with `attachment.hookEvent` (`SessionStart`, `PreToolUse`) to see which hooks ran.

**Results:** measured this way, Woho's per-call figures were in the same range as the CLI's and the VS Code extension's, both for context read from the prompt cache and for output. Calls per prompt were also similar. The higher total usage came from using Woho more, not from bigger requests.

**Limit:** calls that never reach the transcript, such as prompt suggestions, don't show up here. For those, compare Claude's usage meter over similar work.
