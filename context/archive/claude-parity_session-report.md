---
type: state
status: archived
tags:
  - archive
---

> Archived 2026-12-02. Historical record; durable facts moved to [[current-state]], [[known-issues]], [[dependency-upgrades]] and `context/features/`. The `dep-upgrade` worktree and the `origin`/`upstream` remotes no longer exist.

# Claude VS Code parity: session report

This is the full record of the session that carried out `docs/superpowers/plans/2026-11-25-claude-vscode-parity.md`, from the first task on 25 November 2026 to the last commit on 27 November 2026. The hand-off for whoever picks this up next is `claude-parity_hand-off.md`. The working ledger with every review, ruling and deferred finding is `.superpowers/sdd/2026-11-25-claude-vscode-parity/progress.md` (git-ignored).

## Outcome

- All 50 tasks of the plan are implemented, reviewed and committed on `main`. Nothing is pushed.
- The only open plan items are Task 50 Steps 2 and 3: a side-by-side walkthrough of the plan's Parity Matrix in the dev app next to VS Code, and a follow-up entry for every row that differs. Both need a person at the GUI.
- 108 commits are from this session: 47 `feat`, 51 `fix`, 4 `test`, 1 `style` and 5 docs. Together they change about 31,500 lines added and 2,500 removed.
- Final verification at `391bba0`:
  - a normal (non-test) `cargo check` of every touched crate is clean;
  - `agent_chat` passes 399/399; `agent_harness` passes lib 298 and `claude` 40;
  - the `wu` link parser (30), `project_panel` (137), `git_ui` (178), `terminal` (109), `i18n`, `settings`, `settings_ui` and `script/check-keymaps` pass;
  - clippy shows only two warnings that existed before the session.

## Timeline

| When | What happened |
|---|---|
| 25 Nov, afternoon | You asked for the full plan to be implemented. The ledger, binding constraints and a pre-flight scan of task dependencies were set up. Task 1 was committed at 14:03. |
| 25 Nov, 14:03 to 26 Nov, 02:31 | Phases 0 to 5 and most of Phase 6 (Tasks 1 to 25). One task at a time: implementer, reviewer, fix round when needed. |
| 25 Nov, evening | Drive E: filled up. `target/debug/incremental` had reached 169 GB, and `cargo trim` does not shrink it. I deleted that folder (it is only a rebuild cache) and added a rule for implementers. |
| 26 Nov, morning | You asked about progress and ETA, then why tasks were slow. A timing analysis of the subagent logs showed where the hours went (see "Where the time went"). You asked to update the plan with four process changes: narrower per-task tests, phase-end checks, mostly Sonnet, and overlapping the next task with the previous review. |
| 26 Nov, 09:17 to 11:24 | Tasks 26 to 32 under the faster process, then the Phase 6 check. |
| 26 Nov, ~11:30 | With a one-hour budget you asked me to finish Phase 6, verify nothing was broken, update the ledger, commit and stop. The plan progress (`edb7582`) and the first hand-off (`d63b1af`) were committed, and the session stopped. |
| 26 Nov, 11:53 | You committed your own work: the dependency bump `a00b1cc` and the bundle and CI changes. |
| 26 Nov, 14:05 | You asked to continue. Work resumed at Task 33 on a clean tree. |
| 26 Nov, 14:37 to 23:12 | Phases 7 to 10 (Tasks 33 to 49), each followed by a phase check. |
| 26 Nov, ~21:30 | Task 46's probe showed the CLI only accepts `desktop`, `mobile` or `vscode` as the plugin-drawing surface. You decided: "present wu as vs for now". |
| 27 Nov, 00:03 to 00:45 | Task 50: feature notes, the final whole-branch review, one fix wave of 9 commits, one regression fix, and the final docs. |

Your own commits made during the session (bundle and `.deb` work, the remote tunnel spec and plan, the merge of PR #1, the dependency bump) are interleaved in `git log`. Every task review was scoped to the task's own commits, so none of your work was reviewed or changed.

## How the work was run

The plan was executed with the superpowers subagent-driven-development workflow, with me as the controller.

- Each task got a brief and its own implementer subagent. The implementer wrote the tests listed in the plan, saw them fail, implemented the change, saw them pass, and made one local commit by explicit pathspec.
- A separate reviewer subagent then read the task's diff against the plan and the binding constraints and returned "Approved" or "Needs fixes".
- On "Needs fixes", the same implementer made a fix round and a re-reviewer checked it. 24 reviews asked for fixes. Two tasks (35 and 44) needed a second round. No task needed more.
- Findings that were real but not worth blocking on were recorded as "minor (deferred)". There are 71 of them in the ledger.
- Real-CLI behaviour was checked with scratch scripts that drive `claude` over stream-json, or by reading the installed VS Code extension. No temporary debug code went into the product.
- Rules learned along the way were added to `constraints.md` and applied to every later task:
  - commit by pathspec only;
  - never commit the root `Cargo.lock` while your bump was in progress;
  - the HIDDEN_COMMANDS inversion;
  - the disk-space rule;
  - the non-test build rule.

Two process changes came from you:

1. From Task 27 on, the faster process applied:
   - implementers ran only the tests for the code they touched, and full suites plus clippy ran once per phase in a phase check;
   - most implementers used Sonnet, with Opus kept for risky tasks;
   - the next task started while the previous review was still running;
   - small tasks in the same area were batched (Tasks 30 and 31).

   When two agents touched the same files, the earlier task's fix round was held until the later task committed. This stopped one pathspec commit from sweeping in another agent's changes.
2. You asked for no speed-up that would cost code quality. So the review and fix-round loop and the final review were kept intact. Only repeated whole-suite runs were cut.

## Where the time went

From the subagent logs (agents ran in parallel, so agent-hours are more than wall-clock time):

| Activity | Implementers (25.3 h) | Reviewers and checks (5.8 h) |
|---|---|---|
| Model reading, thinking and writing | 68 % | 69 % |
| `cargo test` | 15 % | 11 % |
| Waiting on background builds and tests | 6 % | – |
| clippy | 3 % | 5 % |
| `cargo build` / `check` | 2 % | 2 % |
| Other shell, CLI probes, edits, git | 6 % | 13 % |

The slowest implementer runs were these. Every one was dominated by model time, not compilation.

| Task | Minutes |
|---|---|
| 35 (filters, mark unread) | 79 |
| 40 (Focus view and settings) | 68 |
| 33 (archive) | 64 |
| 20 (terminal mentions, PDFs) | 63 |
| 18 (Fix with Claude) | 63 |

## What was built

| Phase | Tasks | Features |
|---|---|---|
| 0 Foundations | 1-3 | fake-CLI tests run on Windows; a request/response control channel to the CLI; typed permission prompts and decisions |
| 1 Permissions and plan mode | 4-7 | always-allow with a chosen destination, deny with a reason, editable Bash command; Plan mode; plan approval card; comments on a plan, Open plan, `/plan` |
| 2 Reviewing edits | 8-11 | proposed edits in a diff tab with Accept and Reject; per-change decisions; dirty buffers saved before Claude reads or edits them |
| 3 Checkpoints | 12-14 | file checkpoints and prompt ids; rewind code to a message; fork from any message, fork and rewind, `/fork`, `/rewind` |
| 4 Editor context | 15-20 | selection and open file sent automatically; `@file#5-10` mentions and Alt+K; Add to Chat from the project and git panels; Fix with Claude; Resolve Merge Conflicts; `@terminal:` mentions and PDF attachments |
| 5 IDE tools | 21-23 | in-process `getDiagnostics` tool; a WebSocket IDE server and lock file so `claude` in a wu terminal connects to wu; `openDiff`, selection notifications, `CLAUDE_CODE_SSE_PORT` |
| 6 Dialogs and commands | 24-32 | `/status`, `/hooks`, `/memory`, `/skills`, `/sandbox`, output styles, `/mcp`, `/permissions`, `/plugins`, `/usage`, context breakdown, `/export`, `/copy`, `/login`, `/logout`, `/btw`, thinking switch and Ctrl+O, a sectioned command menu |
| 7 Session list | 33-37 | archive and auto-archive; custom groups and multi-select; filters; mark unread; tab status dot; titles synced with the CLI; reopen a closed chat; chat shortcuts; continue an interrupted turn after a restart |
| 8 Composer and transcript | 38-43 | prompt suggestions; per-task Stop, run in background and live output; Focus view and a batch of settings (Escape stops, environment variables, process wrapper, bypass switch, and more); `wu://agent/...` links; chats in git worktrees; transcript polish (NotebookEdit, SendUserFile, invisible-character stripping, cache clock, `use_terminal`) |
| 9 Remote | 44-45 | Remote Control; Claude cloud sessions in Continue Saved Chat (Web tab) |
| 10 Plugin drawing | 46-49 | recorded protocol fixtures; tree model and attach lifecycle; plugin-drawn transcript rows; plugin panes in the side pane |

Feature notes for each area are in `context/features/claude-*.md` (commit `10bbfe5`).

## Task log

"Clean" means the first review approved the task. A fix entry names the main problem the review found.

| Task | Feature | Commits | Review |
|---|---|---|---|
| 1 | Fake-CLI tests on Windows | 883a2f1 | clean |
| 2 | Control channel | 8630862 | clean |
| 3 | Typed permission prompts | 8090627 | clean |
| 4 | Always-allow, deny reason, command editing | 4c17917, 5613d9b | fix: permission cards of other agents stopped working |
| 5 | Plan permission mode | 81d07f0 | clean |
| 6 | Plan approval | c64287e, 8dcf96a | fix: a race between the mode switch and Allow; no fallback when Auto is refused |
| 7 | Plan comments, `/plan` | 10812d0, f951357 | fix: a pending quote took over Enter |
| 8 | Proposed edits and decisions | 1c73e46 | clean |
| 9 | Edit review diff tab | b814e6c | clean |
| 10 | Per-change accept and reject | 7ed7a07, 5028375 | fix: change decisions keyed only by start line |
| 11 | Save before Claude reads or edits | 6cf0461, 724c6f2 | fix: a late save could overwrite Claude's edit |
| 12 | Checkpoints and prompt ids | faf1774 | clean |
| 13 | Rewind code | 201f6b4 | clean, safety items carried to Task 14 |
| 14 | Fork from a message | 4c8319a, ccfe19b | fix: rewind target drifted while the confirm dialog was open |
| 15 | Selection and open file context | 76410fa, 8cd1a59 | fix: a dismissed selection was sent again after edits |
| 16 | File mentions with line ranges, Alt+K | 9bc22be, c29e680 | fix: Alt+K picked the wrong chat |
| 17 | Add to Chat from panels | 24c649e | clean |
| 18 | Fix with Claude | c4c595d, 1c723e8 | fix: unquoted mention; hidden context sent with unrelated messages |
| 19 | Resolve merge conflicts | 82c7550, a4d036c | fix: prompt glued onto typed text |
| 20 | Terminal mentions, PDFs | 5443d8b, ea79e1a | fix: terminals with the same title collapsed into one |
| 21 | Editor diagnostics tool | 79a1433 | clean |
| 22 | IDE server | 78d0b27, f0bf016 | clean, hardening carried to Task 23 |
| 23 | Terminal Claude connects to wu | aca087e, a5f8963 | approved; three edge cases fixed at once |
| 24 | Status, hooks, memory, skills, sandbox dialogs | 2dbd36b, 502e2ce | fix: HIDDEN_COMMANDS (plan defect); output-style picker silently did nothing |
| 25 | MCP servers | a4d8cd9, eb6d8a1 | fix: stdio servers stored unstartable; stale list |
| 26 | Permission rules | 56a9876 | clean |
| 27 | Plugins and marketplaces | a732439 | clean |
| 28 | Usage, context, export, copy | 7d2c712 | clean |
| 29 | Sign in and out | 6728aa3, a871357 | fix: "Sign in" on the not-logged-in notice never fired |
| 30, 31 | `/btw`; thinking for any model | 2be0646, 8c855f3, 5987bb1 | fix: `/btw` timed out after 30 s instead of 5 min |
| 32 | Command menu sections | a934652 | clean |
| Phase 6 check | | ff382ff, 25624f4, b9a8bb3 | `/btw` cancelled when the chat closes; thinking default made truthful |
| 33 | Archive and auto-archive | 721a3ae, f9b7805 | fix: restored tabs were archived at launch |
| 34 | Chat groups | 6e2c7c3 | clean |
| 35 | Filters, mark unread | dafa4c7, 614b8f6, 52ccc04 | two fix rounds: "Mark as unread" was undone immediately |
| 36 | Title sync, chat shortcuts | 8ba2cfd | clean |
| 37 | Continue an interrupted turn | 7dd7f1a | clean |
| Phase 7 check | | b533757, 73c351f, 7497cdb, 7e3089c | slow CLI startup no longer kills a resumed turn; env-strip test |
| 38 | Prompt suggestions | 84130fe, d97c151 | fix: suggestions paused when the window lost focus |
| 39 | Per-task stop, background, output | eff0bb2 | clean |
| 40 | Focus view and settings batch | 394dbf8, bece447 | fix, critical: the normal build no longer compiled |
| 41 | `wu://` links | 1152df3, dc552b7 | fix: a link could start a Claude run |
| 42 | Worktree chats | 7f4e61e, 7bda7df | fix: entry point unreachable with one agent enabled |
| 43 | Transcript polish | 26c3865 | approved; one item moved to the phase check |
| Phase 8 check | | 644e070, 29ff94c, 2c80d25, 7735ec7, 0319a23 | launch settings used for commit messages; cache clock fixes |
| 44 | Remote Control | 47fec16, 4ba80f9, d9f0b0d | two fix rounds: indicator stuck on error; cleanup could spawn a CLI process |
| 45 | Cloud sessions | 2ba600e, 74d61be | fix: cloud listing on every picker open |
| Phase 9 check | | f8664b6 | test lint fix |
| 46 | Plugin drawing fixtures | 46a7746 | clean |
| 47 | Drawing tree model and attach | 7aab6f5, 86d5c16 | fix: interactive children dropped |
| 48 | Plugin-drawn rows | 2315943, bcf7260 | fix: rows froze when their props changed |
| 49 | Plugin panes | a837d39, 3fc8ecc, 015f363 | fix: panes outlived the run and spawned CLI processes |
| Phase 10 check | | – | all green, no fixes |
| 50 | Feature notes, final review | 10bbfe5; 00c59a6..2a88986; 391bba0 | see below |

## Final review

An Opus reviewer read the whole branch (`53764b7..015f363`, crates and assets). It found nothing critical and three important problems:

- after you edited Claude's Bash command, "Always allow" saved a rule for the original command;
- releasing an idle chat after 15 minutes also cut off Remote Control;
- one-off CLI commands (`/mcp`, plugin installs, permission-rule edits, `/logout`) ignored your environment variables and process wrapper.

I added items from the deferred list that mattered more than they first looked:

- turning off "allow bypass permissions" did not reach chats already running;
- invisible or direction-reversing characters were allowed in `wu://` link prompts;
- the context card started a CLI process for a brand-new chat;
- Ctrl+Shift+Esc on Windows is taken by Task Manager;
- a full request queue counted as a dead run.

One fixer committed all of it in 9 commits (`00c59a6..2a88986`). The re-review confirmed 9 of 9 fixed. It also found one regression from the wave itself: a chat whose bypass was turned off kept the bypass process if the CLI refused the live switch. That was closed in `391bba0` and verified by the full `agent_chat` suite and a non-test build.

## Problems during the session

- **Task 40 broke the normal build.** It called a test-only settings API from product code. Test runs compile with test features, so the tests passed. The reviewer caught it and `bece447` fixed it. From then on, every commit also needed a plain `cargo check` without `--tests`.
- **Drive E: full (169 GB in `target/debug/incremental`).** I deleted the folder and added a rule telling implementers to do the same instead of running `cargo trim`.
- **Repeated reports from subagents.** The Task 19, 40 and 44 implementers kept sending the same report. I stopped them and resumed them by message when a fix round was needed.
- **A plan defect in HIDDEN_COMMANDS.** The plan said to remove wu's command names from the CLI's hidden list. Doing that would push wu's own commands to `/wu:<name>`. I reversed the rule, and a test now enforces it.
- **The cloud-sessions probe (Task 45) was refused by the CLI** because the session was started from inside Claude Code. I did not bypass the guard. The tests use synthetic fixtures built from the extension's schema, and the real check is on your manual list.
- **Restoring the line-ending-only files was blocked.** A Task 38 merge left `dictation.rs`, `diff_view.rs` and `attachments.rs` differing from HEAD only in line endings. `attachments.rs` was later committed by Task 43. My `git checkout --` for the other two was blocked by the safety check, so they are still modified.
- **`agent_harness` `tests/opencode.rs` fails.** Its tests use `/tmp` as the working folder. On Windows that is `E:\tmp`, which no longer exists. It is an environment problem that predates this work.
- **The flaky test `send_now_shows_the_message_and_queue_order_survives_idle`** fails under full-suite load and passes alone. It predates this work and was not chased.

## Decisions I made on your behalf

Each one is recorded in the ledger with its cost if wrong.

1. I did not run the GUI "manual check" steps (subagents cannot click in a GPUI window). Tests cover the logic, and the checks are listed in the hand-off. If wrong: a UI-only defect gets through.
2. Real-CLI probes used scratch scripts, not temporary debug actions in the app. If wrong: small headless-versus-in-app differences.
3. I did not commit the root `Cargo.lock`/`Cargo.toml` while your bump was uncommitted. Once you committed it, tasks committed their own lock changes.
4. I left the Task 50 side-by-side walkthrough to you.
5. I never ran `/logout` against your account.
6. I left the existing clippy warning in `usage.rs` alone.
7. Where a file was not rustfmt-clean, I formatted the changed lines by hand instead of reformatting the whole file.
8. The chat's permission mode follows what the CLI reports (Task 6, covering a Task 5 gap). If the CLI reports Ask instead of Auto, the chat stays on Ask.
9. I fixed some edge cases at once instead of deferring them: two plan-card cases, four rewind safety checks, IDE server hardening, the save-hook data-loss race, and three Task 23 diff-tab cases. I also chose that the automatically opened edit review does not take keyboard focus.
10. A forked chat is titled "Title (2)", not "Title (fork)".
11. Wu's own commands stay in the CLI's hidden-command list (plan defect, see above).
12. The output-style picker only works while Claude is running.
13. `claude mcp add`/`remove` use the extension's argument order.
14. Permission rules are edited with `claude edit-permission-rules --json`, because the settings update call rejects `permissions`.
15. The sign-in flow sends the wait request before the pasted-code callback, as the extension does.
16. The first auto-archive pass waits 60 seconds after launch so restored tabs are not archived.
17. Plugin links open without a confirmation prompt, like links in Claude's replies.
18. `surface: "vscode"` for plugin drawing, on your instruction. It is one constant, `SURFACE` in `crates/agent_chat/src/chat_view/plugin_ui.rs`, and nothing else identifies wu as VS Code.
19. I added one commit after the final fix wave to close the bypass regression that wave introduced.

## Behaviour changes to know before pushing

- **Thinking.** Wu chats force thinking on when the Thinking option is On or unset, which overrides `alwaysThinkingEnabled: false` in `~/.claude/settings.json`. Choose Off in the model picker to stop it.
- **Deny.** Deny on a Claude permission card now stops the turn, as the extension does.
- **Plugin surface.** Plugin drawing announces wu as `vscode` (see decision 18).
- **Auto-archive.** Chats that were archived under the old `archived: true` flag load as archived.
- **Windows shortcuts.** Ctrl+O in the agent chat now shadows Open Files on Windows and Linux. "New chat in tab" on Windows also has Ctrl+Alt+Shift+Esc.

## Still open

These are for you. The details are in `claude-parity_hand-off.md`.

- Task 50 Steps 2 and 3: the walkthrough against VS Code.
- 40 manual GUI checks, one or more per task, listed in the hand-off.
- These were never run against your real CLI or account:
  - the save-before-edit hook;
  - Remote Control on and off;
  - the cloud Web tab;
  - whether a one-off `--resume` command writes to a chat's transcript;
  - leftover `claude.exe` processes after quitting on Windows.
- The `origin` remote URL contains a plaintext GitHub token. Rotate it and switch to a credential helper.
- Restore `dictation.rs` and `diff_view.rs` with `git checkout --`.
- Delete the empty `~/.claude/dev-mods/1d05f56d-…/` folder that the CLI created during the Task 46 probe.
- Review the 71 deferred minor findings: `grep "minor (deferred)" .superpowers/sdd/2026-11-25-claude-vscode-parity/progress.md`.
- Push when satisfied. After that, the ledger folder can be deleted.
