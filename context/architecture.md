---
type: architecture
status: active
area: repo
tags:
  - context
---

# Architecture

Zed's editor core (GPUI, workspace, project, LSP, extensions) plus Woho additions, mainly Agent Chat. Only Woho-specific parts are described here; Zed internals: upstream code and `crates/gpui/docs/`.

## High-level flow (Agent Chat)

1. `agent_chat` UI (panel or tab) collects the prompt, mentions, attachments and editor context.
2. `agent_harness` spawns the user's agent CLI and speaks its protocol.
3. Claude: `claude --print --input-format stream-json --output-format stream-json` (`build_command` in `crates/agent_harness/src/claude.rs`). No added system prompt, no `--setting-sources` restriction ([[ADR-003-claude-via-user-cli]]).
4. CLI output is normalized (`claude/normalize.rs`) into transcript rows rendered by `chat_view`.
5. Control requests (permissions, settings, MCP, plugins, rewind) travel over the same stream ([[claude-dialogs-and-commands]], [[claude-permissions-and-plans]]).

## Major modules

- `crates/agent_harness/src/`: one module per agent (`claude.rs` + `claude/`, `codex.rs`, `opencode.rs`, `antigravity.rs`, `acp.rs`); shared `proto.rs` (prompts, decisions), `process.rs`, `catalog.rs` (models), `usage.rs`, `model_context.rs`.
  - `claude/wire.rs`: stream-json frames, incl. `ui_*` plugin-drawing frames and the presave callback.
  - `claude/catalog.rs`, `history.rs` (titles shared with the CLI), `cloud.rs` (claude.ai/code sessions), `discovery.rs`.
- `crates/agent_chat/src/`: `session.rs` (run state, queue, rewind, fork, archive, remote control), `chat_view.rs` + `chat_view/` (transcript, composer, dialogs, edit review, plugin UI, side pane), `agent_panel.rs` (chat list), `slash_commands.rs`, `ide_server.rs`, `saved_chats.rs`, `agent_chat_settings.rs`.
- `crates/woho/`: app entry, `woho://` open listener (`src/woho/open_listener.rs`).
- `crates/auto_update`, `crates/release_channel`: updater and compile-time channel ([[linux-build]]).
- `crates/remote_server`: remote/WSL server, built only on request ([[deployment]]).

## Runtime boundaries

- One foreground (UI) thread for entities and rendering; background work via `cx.background_spawn` ([[gpui]]).
- Agent CLIs are child processes. Woho reads the user's `~/.claude/settings.json` (or `$CLAUDE_CONFIG_DIR`), e.g. for the thinking default; permission rules are written through the CLI ([[claude-dialogs-and-commands]]).
- IDE server: local WebSocket + lock file so a `claude` in a Woho terminal connects back (`CLAUDE_CODE_SSE_PORT`) ([[claude-ide-server]]).
- Remote/WSL: `remote_server` installed on the host under `~/.woho_server` / `~/.woho_wsl_server`.

## Important tradeoffs

- Reuse the user's CLI instead of API calls: no keys, same hooks/plugins/CLAUDE.md as the terminal; Woho depends on the CLI's protocol and accepted values (e.g. plugin `surface`, [[ADR-004-plugin-surface-vscode]]).
- Native dialogs replace CLI TUI screens ([[claude-dialogs-and-commands]]).
- Hard fork: free to diverge, upstream fixes cost manual merges ([[upstream-sync]]).

## Default settings and fonts

- `assets/settings/default.json` accepts `"linux"`, `"macos"` and `"windows"` override blocks, merged into the defaults for the running OS (`SettingsStore::parse_default_settings` in `crates/settings/src/settings_store.rs`). Use them for per-platform defaults instead of code.
- Every `.ttf` under `assets/fonts/` is loaded at startup (`Assets::load_fonts` in `crates/assets/src/assets.rs`). Adding a font needs no code: drop the files in a new folder with the license.

## Adding a git operation

A new git command must reach every layer, or remote projects / tests break. Copy an existing op (`rename_branch`, `cherry_pick`). Example: `create_tag` ([[git-graph-tags]]).

- `crates/git/src/repository.rs`: `GitRepository` trait method + `RealGitRepository` impl (`git_binary_in_worktree()` + `executor.spawn`).
- `crates/fs/src/fake_git_repo.rs`: `FakeGitRepository` impl (only two implementors of the trait).
- `crates/project/src/git_store.rs`: `Repository::<op>` via `send_job`, matching `RepositoryState::Local` (backend) and `Remote` (proto request); `handle_<op>` handler + `client.add_entity_request_handler` in `GitStore::init`.
- `crates/proto/proto/git.proto` message; `zed.proto` envelope with the next id (the `// current max` comment marks the highest); `crates/proto/src/proto.rs` in three lists: priority (`Background`), request→response (e.g. `Ack`), and entity messages.
- Remote push-like ops: reuse `Repository::push` with explicit refspecs (e.g. `refs/tags/<name>`) instead of a new op; it already handles askpass and remote forwarding.

## Related decisions

- [[ADR-001-woho-hard-fork]], [[ADR-002-claude-token-defaults]], [[ADR-003-claude-via-user-cli]], [[ADR-004-plugin-surface-vscode]], [[ADR-005-default-settings-and-fonts]].
- TODO: Codex/OpenCode/Antigravity integrations have no notes yet.
