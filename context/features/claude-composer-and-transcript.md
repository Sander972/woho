---
type: feature
status: active
area: agent_chat
tags: [claude, composer, transcript, settings]
---

# Claude composer and transcript extras

Smaller chat behaviors added for Claude Code parity: prompt suggestions, per-task controls, the extension's settings, `woho://` links, worktree chats and transcript polish. Code: `crates/agent_chat/src/chat_view/composer.rs` and `session.rs` (suggestions), `crates/agent_chat/src/chat_view/background_tasks.rs` (tasks), `crates/agent_chat/src/agent_chat_settings.rs` (settings), `crates/woho/src/woho/open_listener.rs` and `agent_chat.rs` (links), `crates/agent_chat/src/agent_panel.rs` and `chat_view.rs` (worktrees), `crates/agent_chat/src/chat_view/attachments.rs` and `crates/agent_harness/src/claude/normalize.rs` (polish).

## Behavior

- Prompt suggestions (`prompt_suggestions`, default false since 2026-12-01 because each suggestion is an extra model call that the transcripts don't record, see [[claude-token-usage]]): after a turn a gray suggestion appears in the empty composer, Tab fills it without sending, typing clears it. They pause only while the chat is hidden (a blurred window does not count), and a suggestion is dropped when the agent starts or resumes a turn on its own.
- Background tasks, see [[background-tasks]]: each task row has Stop (`stop_task`, only that task), a running Bash row has "Run in background", and the card tails live output. The chip counts background tasks only.
- Extension settings, all under `agent_chat`: `escape_stops`, `scroll_to_bottom_on_send`, `show_message_timestamps`, `context_usage_threshold`, `spinner_verbs`, `environment_variables`, `process_wrapper`, `allow_bypass_permissions`, `use_terminal`, and `send_with: "modifier_enter"` for Ctrl/Cmd+Enter. Focus view toggles with Ctrl+Alt+F or `/focus` and is saved with `settings::update_settings_file`.
- Launch settings (`ClaudeLaunch` in `proto.rs`): environment variables are added after woho's own, except `CLAUDE_CODE_SSE_PORT` and `CLAUDE_CODE_RESUME_*`, which woho controls. The process wrapper runs with the path of `claude` as its first argument and never through a shell. They also apply to control and probe launches and to commit messages, and they are part of the discovery cache key.
- `woho://agent/open?session=<id>&prompt=<text>` opens a chat with the prompt waiting in the composer (never sent), and `woho://agent/install-plugin?plugin=<name>&marketplace=<name>` asks for confirmation before running `claude plugin install`. The prompt is capped at 10,000 characters with no control characters, a session id must be safe, and a plugin or marketplace name cannot start with `-` or hold whitespace. A link never resumes a cut-off turn or starts a run.
- Worktree chats: `NewClaudeChatInWorktree` (command palette and the new chat menu) creates a git worktree and starts a Claude chat in it. A banner shows only in linked worktrees, named after the parent folder for worktrees woho created (`<dir>/<name>/<repo>`). Failures show a toast.
- Polish: `use_terminal` opens new Claude chats as `claude` in a terminal tab, `SendUserFile` rows open the file, `NotebookEdit` renders as an edit, pasted invisible characters are stripped with one notice (a joiner between emoji parts stays), and the footer shows a prompt cache countdown ("Cache 4m") from real usage frames only, keeping the 1 hour TTL once seen.
- Chat box controls (2026-12-15, `model_picker.rs`, `chat_view/composer.rs`, mockup `docs/superpowers/specs/2026-12-15-agent-chat-compact-controls-mockup.html`): the model button opens one compact menu (Favorites / All model list with search, effort dots, Ultracode and fast mode switches, other model options, Permissions). `agent_chat.composer_controls` moves each of `effort`, `ultracode`, `fast_mode`, `model_options` and `permission_mode` into the chat box row instead; permission mode defaults to the row, next to the microphone. It replaced `agent_chat.model_picker` (Full / Compact) and the big effort slider. The user checked it in the dev app on 2026-12-15.
- Ultracode is a Claude model option (`view::ULTRACODE_OPTION`), sent as the CLI's `ultracode` flag setting at the chosen effort, because Claude Code treats it as separate from effort. Ultrathink is no longer an effort level: in the CLI it is a word the user types in a prompt. Chats saved with the old `ultracode` or `ultrathink` effort load as X-High. See [[ADR-006-ultracode-option-no-ultrathink]].
- Model list (`with_discovered_models` in `claude/catalog.rs`): woho asks the CLI for its models on every launch (the `models` array of the `initialize` reply, kept in memory only, refreshed after 60 s), so a new model appears once the installed `claude` knows it. The CLI's `default` row is named "Default (recommended)" and resolves to the same id as the alias row after it, so since 2026-12-22 the picker takes that alias row's name ("Opus 5.6") and never shows the "Default" name (with no alias row it shows the model id). Bare aliases from the user's settings (`"model": "opus"`) are dropped from the live list too, so every row is a model name with its version; they still show in the offline fallback. `static_models` is the offline fallback and the source of curated options; its entries override the CLI's name and description for the same id and stay listed even when the CLI drops them. The user asked on 2026-12-22 for rows that are only a model name with its version, no "Default" and no aliases.
  - When the picker looks stale after a model release, read what the CLI reports before changing code: run the `initialize` probe in [[claude-remote]] and print `response.response.models`. Each entry has `value` (an alias such as `default`, `opus`, or a full id), `resolvedModel` (only on alias rows), `displayName`, `description`, `supportedEffortLevels`, and the flags `supportsFastMode`, `supportsThinkingOff`, `supportsAutoMode`, `supportsAdaptiveThinking`, `overflow` (older models). Seen with CLI 2.1.355 on 2026-12-22.
- Reply context menu (2026-12-03, `render_reply` in `chat_view.rs`): right-click on an agent reply shows the link menu over a link, else a "Copy" entry when text is selected (`Markdown::context_menu_selected_text()`, plain rendered text). TODO: not verified by hand in the dev app.

## Not done

- Whether foreground parallel subagents should count in the "N agents" chip is an open question for the user.
- The main Stop still ends the whole run when woho knows of background tasks.
- A queued message's editor context is invisible, and Ctrl+O now toggles thinking rows, see [[claude-dialogs-and-commands]].
- The selection "Copy" right-click menu covers agent replies only, not user messages or thinking rows.
- The `vscode://anthropic.claude-code/open` scheme is not claimed, only `woho://`.
- Model list gaps (2026-12-22), all in `claude/catalog.rs`:
  - `static_models` stops at Fable 5.1 / Opus 5.5 / Sonnet 5 / Haiku 4.5, so the offline fallback shows no 5.6 models, and it still shows a bare alias from the user's settings.
  - Two "Haiku 4.5" rows: the static id is `claude-haiku-4-5`, the CLI reports `claude-haiku-4-5-20251001`.
  - A model known only from the CLI gets no Fast Mode switch, although the CLI reports `supportsFastMode` (true for Fable 5.2), and no Context Window choice, because the CLI no longer lists `[1m]` variants. TODO: which context size such a model (Opus 5.6) gets by default was not checked.
  - TODO: the "Opus 5.6" name and the missing "opus" row were not checked in the dev app (commits `0ad5901b`, `c4081267`).
- The Ultracode control shows for models whose catalog entry offers it, not from the CLI's `ultracodeAvailable` (which also needs workflows enabled), and turning it on still restarts the Claude process instead of using `apply_flag_settings`.
