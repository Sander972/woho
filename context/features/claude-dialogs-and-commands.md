---
type: feature
status: active
area: agent_chat
tags: [claude, slash-commands, dialogs]
---

# Claude dialogs and slash commands

The slash commands that open settings-style screens in the Claude Code extension have native woho equivalents: modal dialogs plus a sectioned command menu. Code: `crates/agent_chat/src/chat_view/claude_dialogs.rs` (`ClaudeDialog`, `DialogSection`, `RowAction`, `LoginDialog`, `/export`), `crates/agent_chat/src/slash_commands.rs` (`AppCommand`, sections, `/woho:` renaming), `crates/agent_harness/src/claude.rs` (`HIDDEN_COMMANDS`).

## Commands

- Customize section: `/mcp`, `/skills`, `/output-style`, `/hooks`, `/permissions`, `/memory`, `/status`, `/sandbox`, `/plugins`. Context section: `/export`, `/bookmarks`. Settings section: `/logout`, `/bug`, `/config`, `/focus`, remote control at startup. Model section: `/model`. Plain commands: `/usage`, `/copy [n]`, `/btw`, `/login`, `/tasks`, `/remote-control`, `/plan`, `/fork`, `/rewind`, `/new`, `/resume`, `/stop`, `/diff`, `/files`, `/terminal`.
- Dialogs fetch their rows from the CLI with control requests (`mcp_status`, `get_settings`, `list_permission_rules`, `reload_plugins`, `reload_output_styles`) or by running `claude mcp ...` and `claude plugin ...` for changes. Permission rules are written through the CLI, to the destination the user picks.
- `/export [file]` writes a readable transcript, refusing a path outside the project folder or an existing file. `/copy [n]` copies the nth last reply. `/usage` shows the usage windows with reset times, including model-scoped `limits[]` windows, and a context breakdown by category.
- `/login` and `/logout` run the sign-in flow in a dialog. An `authentication_failed` reply from the CLI shows a not-signed-in notice with a Sign in button. `/logout` signs the user out, so it was never exercised against the real account.
- `/btw` answers a side question in the side pane while the turn continues. It waits up to five minutes and closing the chat cancels pending questions.
- Thinking is a switch in the model picker for models whose capabilities include `supportsThinkingOff`. Ctrl+O (`ToggleThinkingBlocks`, in the `AgentChat` context) expands or collapses every thought row.

## Unknown command warning

- Sending a message whose leading `/name` matches no catalog or Woho command shows a card above the composer: "/name isn't a known command. Sent by mistake?" with "Stop and edit" (`agent_chat::EditMistypedCommand`, Alt-E; Ctrl-Alt-E on macOS, context `AgentChat && mistyped_command`) and a dismiss X. Added 2026-12-03 (`f14b3005`).
- Code: `unknown_command` in `slash_commands.rs`; `MistypedCommand`, `mistyped_command_in`, `edit_mistyped_command`, `render_mistyped_command` in `chat_view/completion.rs`.
- Stop and edit: queued message → `edit_queued` (agent keeps running); working → `stop`, then once the session stops `edit_last_message` if the turn is editable, else only the text comes back to the composer. The command name is selected so typing replaces it.
- Skipped until the agent's command catalog has `loaded`, and for names with non-command chars (`/usr/bin/...`). Setting `agent_chat.warn_unknown_commands`, default true (user's ask read as "a disable switch, off by default").
- TODO: not yet tried in the dev app by the user.

## Decisions

- `HIDDEN_COMMANDS` is inverted from what the plan said. It hides the CLI's built-in commands from the menu, and a visible CLI command with the same name as a native `AppCommand` would push woho's command to `/woho:<name>`. So every native command name must be IN `HIDDEN_COMMANDS` (kept alphabetical), enforced by the `claude_never_shadows_a_woho_command` test and `every_native_command_owns_its_name`. Hiding a name the CLI lacks is harmless, and user-defined commands still show.
- The output style picker needs a live run (it applies `outputStyle` with `apply_flag_settings`), so without one it is disabled with a note instead of persisting through `--settings`.
- Permission rules are edited with `claude edit-permission-rules --json`, because `update_settings` rejects `permissions`.
- Sign-in sends `claude_oauth_wait_for_completion` before the pasted-code callback, as the extension does.
- MCP add and remove follow the extension's argv (`--scope s --transport t -- name target...`, stdio commands split on whitespace). Authenticate and Reconnect are offered only with a live run.
- Thinking (changed 2026-12-01; before, an unset picker forced `alwaysThinkingEnabled: true` and overrode a user's `false`):
  - Unset picker: woho sends no thinking flag, so the CLI applies its own settings layers. `thinking_choice` in `crates/agent_harness/src/claude.rs` returns `None`.
  - Picked On/Off: wins over the user's settings, through `alwaysThinkingEnabled: true` in `--settings` or `--thinking=disabled`, and mid-chat through `set_max_thinking_tokens`.
  - The picker's default display follows `alwaysThinkingEnabled` in `<CLAUDE_CONFIG_DIR or ~/.claude>/settings.json` (`user_thinks_by_default` in `claude/catalog.rs`). Shortcut: project and managed settings are ignored for the display.
  - Why: the user's `~/.claude/settings.json` has `alwaysThinkingEnabled: false`, and woho silently turned thinking back on, adding token usage. See [[claude-token-usage]].

## Limits

- On Windows and Linux, Ctrl+O in a chat no longer opens a file (`workspace::OpenFiles`), a release-note item.
- The output style note is computed when the dialog loads and can go stale while it is open.
- A second concurrent `/btw` answer is plain text, and "Open in Tab" on the side pane only closes it.
- Enter does not submit the MCP add form and Escape closes the whole dialog.
