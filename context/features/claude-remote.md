---
type: feature
status: active
area: agent_chat
tags: [claude, remote-control, cloud]
---

# Claude Remote Control and Web chats

`/remote-control` exposes a live chat on claude.ai and the Claude apps, and the Continue Saved Chat picker has a Web tab that continues a claude.ai/code session as a local copy. Code: `crates/agent_chat/src/session.rs` (`set_remote_control`), `crates/agent_chat/src/chat_view/claude_dialogs.rs` (`stop_remote_control`, startup toggle), `crates/agent_chat/src/saved_chats.rs` (Web tab), `crates/agent_harness/src/claude.rs` and `claude/cloud.rs` (cloud reads).

## Remote Control

- `/remote-control` sends the `remote_control` control request with the chat title as the name and shows the reply's `session_url` in a dialog. It needs a live run.
- The "Remote Control" switch in a Claude chat's footer shows no link. Turned on without a live run, it starts Remote Control once the next run reports `remote_control_available`, and again on every later run of the chat (`AgentSession::switch_remote_control`). A failed start turns it back off with an error. It hides once a live run reports that the account can't use it.
- Availability comes from the run's `initialize` control reply, nested next to `commands`: `{"type":"control_response","response":{"subtype":"success","request_id":…,"response":{"commands":[…],"remote_control_available":true,…}}}`. Read it with `pointer("/response/remote_control_available")` on the value `wire::control_response_to` returns (`report_commands` in `crates/agent_harness/src/claude.rs`). Until 2026-12-21 woho read the top level, never saw the flag, and hid the switch as soon as a chat started (fixed in `1ae50c4a`, test `remote_control_availability_is_read_from_the_nested_initialize_reply`).
- The same reply also carries `remote_control_auto_enable`, `remote_control_auto_connect_default`, `remote_control_auto_on_by_default` and `ide_rc_auto_enable_gate` (CLI 2.1.353); woho reads none of them. TODO: check whether they explain the VS Code extension's behavior.
- Probe what the CLI reports (outside Claude Code's cwd): `(echo '{"type":"control_request","request_id":"probe1","request":{"subtype":"initialize"}}'; sleep 15) | timeout 25 claude -p --input-format stream-json --output-format stream-json --verbose | grep -m1 probe1`
- The link lets anyone holding it drive the chat, so it is shown only on request and never logged.
- A failed or unanswered enable sends a best-effort `enabled: false` so a half-started bridge does not keep exposing the chat, unless the run already ended (then it would only start a one-off process).
- The "start with every session" toggle writes the CLI user setting `remoteControlAtStartup` and applies it to the live run. The CLI starts those sessions on its own, so woho shows no chip for them.

## Web tab

- The tab is offered only for an installed Claude CLI with no provider variable set (Bedrock, Vertex, Foundry, gateway and the like), since those have no claude.ai sign-in.
- Cloud sessions are listed with `list_cloud_sessions` (`user_initiated: true`), filtered to the project's `origin` repository, and only when the Web tab is first chosen. A transcript is read with `get_cloud_session_transcript` pages (at most 500, as in the extension) and opened as a local copy with its history. It is not a live cloud session.
- Reads use a separate reader process with `CLAUDE_CODE_SAFE_MODE`, `CLAUDE_CODE_CONFIG_PROBE` and `CLAUDE_CODE_DISABLE_CRON` set so no MCP server, hook or scheduled task runs, and a 60 second timeout. Any value of `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC` turns the tab off with a message. An unsupported-subtype error hides it.
- Entries without a `parentUuid` chain are kept in order instead of only the tail.

## Limits

- Neither flow was run end to end against a real account. On 2026-12-21 the `initialize` probe above did run from a Bash tool call and returned `remote_control_available: true`. TODO: check in the dev app that the switch stays visible after the first message, and whether it blinks off between run start and the reply.
- Remote (SSH) projects are out of scope, see the parity plan's deferred table.
