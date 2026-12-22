---
type: guide
status: active
area: repo
tags:
  - context
  - testing
---

# Testing

Test commands and traps. Known failing or flaky tests: [[known-issues]].

## Commands

```sh
cargo test -p agent_chat --lib
cargo test -p agent_harness --lib
cargo test -p agent_harness --test claude_models
cargo test -p settings_ui --lib       # zh-CN settings UI strings
cargo test -p settings --lib          # zh-CN schema descriptions
cargo test -p i18n                    # zh-CN strings complete, no stale keys
script/check-keymaps
```

## Standard workflow

- Per change: only the tests for the touched code. Full suites + clippy once per larger batch.
- Then a non-test `cargo check` ([[dev-workflow]]).
- A new failure is first compared against the commit before your change; fix only what you caused.
- When a dependency has a known clippy failure ([[known-issues]]), lint only your crate: `./script/clippy -p <crate> --no-deps`.

## GPUI timers

- Use `cx.background_executor().timer(duration).await` (`cx.background_executor.timer(...)` in `TestAppContext`) for timeouts and delays.
- Not `smol::Timer::after(...)`: GPUI's scheduler may not track it, so `run_until_parked()` reports "nothing left to run".

## Agent CLI tests

- Claude tests drive a fake CLI: `crates/agent_harness/tests/fixtures/fake-claude.sh` (runs through Git Bash on Windows).
- Code that reads `claude_config_dir()` sees the runner's real `~/.claude/settings.json` unless `CLAUDE_CONFIG_DIR` is set: `tests/claude_models.rs` sets it once in `fixture()` (`OnceLock`), `agent_chat` tests in `new_store`.
- Plugin-drawing fixtures: `crates/agent_chat/src/chat_view/fixtures/plugin_ui/README.md`.
- Real-CLI behavior: probe with scratch scripts over stream-json, not debug code in the product.

## Checking a window on Windows without the user's mouse

Worked 2026-12-22 for the About window, from a Python `ctypes` script against a dev app with its own `--user-data-dir` ([[dev-workflow]]):

- Pick the theme in `<dir>/config/settings.json` and bind the action to a plain key in `<dir>/config/keymap.json` (e.g. `"f12": "woho::About"`), then `PostMessageW` `WM_KEYDOWN` / `WM_KEYUP` to the main window.
- Screenshot: `PrintWindow(hwnd, dc, 2)`.
- Drag areas: send `WM_MOUSEMOVE` (client coordinates) and then `WM_NCHITTEST` (screen coordinates) at the same point; `2` = drag, `1` = client. The mouse move is needed because GPUI answers from its last mouse position.
- A posted `WM_NCLBUTTONDOWN` does not start a drag, not even on the main title bar: a real drag has to be tried by hand.

## Common pitfalls

- Multi-crate `cargo check -p a -p b` unifies features (`test-support`) differently, producing errors unrelated to your change. Re-run against a baseline before trusting them ([[dependency-upgrades]]).
- zh-CN tests fail on stale keys too ([[constraints]]).
- Tests read the real `default.json`, so a test that relies on a setting's default breaks when the default changes. Set the setting explicitly in the test (e.g. `update_chat_settings(cx, |settings| settings.prevent_idle_sleep = Some(true))` in `the_computer_stays_awake_while_an_agent_works`, fixed 2026-12-03).
