---
type: issue
status: active
area: repo
tags:
  - context
  - build
  - windows
  - tests
---

# Known issues

Pitfalls, pre-existing failures and workarounds. Rules: [[constraints]]. Procedures: [[windows-build]], [[linux-build]], [[testing]].

## Pre-existing failures

Not caused by recent work; don't bisect. Compare against the parent commit before fixing anything.

- Clippy: `redundant_clone` at `crates/agent_harness/src/usage.rs:172` (clone only needed on macOS; older notes say line 171) and `borrowed_box` at `crates/workspace/src/status_bar.rs:220`. Breaks `./script/clippy -p agent_harness` and dependents. To still lint a dependent crate: [[testing]].
- `cargo test -p settings --lib test_schema_descriptions_are_translated_to_simplified_chinese`: zh-CN key for the `lsp` tasks description still says "Wu language extension tasks" (source says "Woho"). Rename leftover.
- `agent_harness --test opencode` (23 tests): fixtures use `cwd: "/tmp"` = `E:\tmp` on Windows, which doesn't exist, so the folder check (`66df5f1`) rejects it. Recreate `E:\tmp` or use a temp dir.
- `editor` `code_lens::tests::test_code_lens_resolve_only_visible`: `{60, 70, 80, 90}` vs `{70, 80, 90}`, fails at `faf1774` too.
- `markdown` `test_metadata_blocks_store_table_rows`: fails.
- `auto_update` tests hang; `extension_host` `test_extension_store_with_test_extension` sometimes times out.
- Load-dependent, pass alone:
  - `agent_chat` `send_now_shows_the_message_and_queue_order_survives_idle`: fails ~2 of 3 full runs at the second `run_until` in `session.rs` (500 × 10 ms; fake-claude spawn + kill grace). Run alone: `cargo test -p agent_chat --lib send_now_shows_the_message`.
  - `language` `test_bracket_colorization_indices_remain_stable_across_row_chunks`.
- TODO: fix the two clippy lints and the zh-CN key in a separate change.

## Disk space (drive E:)

- Symptom: `failed to create directory target\debug\.fingerprint\...` with `Spazio su disco insufficiente. (os error 112)`; editor writes fail with `ENOSPC`.
- Cause: `target/` grows unbounded across feature sets.
- Fix: `cargo trim` (alias for `cargo sweep --maxsize 25GB`; freed ~67 GB on 2026-11-24). Next debug build is near a full rebuild.
- `target/debug/incremental` is not shrunk by `cargo trim` (reached 169 GB on 2026-11-25): delete that folder; it is only a rebuild cache.

## Windows build and linking

- `Expand-Archive` extracts nothing under pwsh 7: symptom `woho@1.5.0: Failed to copy conpty.dll ... (os error 3)` (also `OpenConsole.exe`), `out/conpty/` empty. `build.rs` spawned Windows PowerShell 5.1 `Expand-Archive`, which exited 0 without writing. Fixed 2026-11-24: `crates/woho/build.rs` uses `tar -xf <zip> -C <dir>` (System32 bsdtar reads .zip; `Command` resolves System32 before PATH, so Git's GNU tar isn't picked). Dev-only: `bundle-windows.ps1` `DownloadConpty` fetches conpty itself.
- LNK4217 flood linking `woho` / `remote_server` (`wasm_*` / `wasmtime_*` "defined in wasmtime_c_api ... imported by libtree_sitter"): tree-sitter declares the wasmtime C API `dllimport` while wasmtime links statically. Harmless. Silenced with `cargo:rustc-link-arg=/IGNORE:4217` in `crates/woho/build.rs` (msvc block) and `crates/remote_server/build.rs`. TODO: `remote_server` not yet verified by a rebuild.
- `cmake` not on Git Bash PATH: `wasmtime-c-api-impl` build script panics `failed to spawn cmake ... program not found` (first test/run build after a cache clean). Use the copy bundled with VS Build Tools (2026-12-14): `export PATH="$PATH:/c/Program Files (x86)/Microsoft Visual Studio/18/BuildTools/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin"`.
- LNK4104 in `explorer_command_injector` (`DllGetClassObject` should be PRIVATE, from rustc's `lib.def`): harmless, silenced with `/IGNORE:4104` in its `build.rs` (verified).
- `RC2135 : file not found: <other checkout>\crates\windows_resources/../woho/resources/windows\app-icon-dev.ico`, build scripts of `cli` and `woho` panic at `windows_resources.rs:120`: the cached `windows_resources` has the path of another checkout compiled in (2026-12-22: the deleted `D:\Ale\woho-verify`). Fix: `touch crates/windows_resources/src/windows_resources.rs`, then rebuild.
- Inno Setup Chinese messages drift after an Inno upgrade ("not recognized" / "has not been defined for the simplifiedChinese language"): replace `crates/woho/resources/windows/messages/Default.zh-cn.isl` with `https://raw.githubusercontent.com/jrsoftware/issrc/main/Files/Languages/ChineseSimplified.isl` (now official, not `Unofficial/`; not in the local Inno install). Synced for Inno 6.7.3 on 2026-11-24. `[UninstallRun]` entries need `RunOnceId` or ISCC warns.

## Shell and WSL from Windows

- `cargo build ... | tail` exits 0 even when the build fails, so an old `target/debug/woho.exe` gets launched as if it were new (2026-12-22). Start with `set -o pipefail &&`, and check the exe's timestamp.
- New `.sh` files committed from Windows lose the exec bit (`100644`): `git add --chmod=+x <file>`, check `git ls-files -s <file>` shows `100755`. A later `git reset` on the untracked file drops the mode, so stage it last (2026-11-25, `build-dev.sh` / `build-stable.sh`).
- `grep -c $'\r' <file>` in Git Bash reports `0` for CRLF files (2026-12-01). Check from WSL: `head -1 <file> | od -c` inside `wsl.exe -d Ubuntu-26.04 -- bash -c '...'` ([[linux-build]]).
- `$VARS` inside `wsl.exe ... bash -lc '...'` from Git Bash arrive empty in compound commands (`cp: missing destination file operand`). Use literal paths.
- `bundle-deb` with an absolute `CARGO_TARGET_DIR` prints a broken hint (`sudo apt install .//home/...`); the `.deb` is fine ([[linux-deb]]).
- `\n` in a `python - <<'EOF'` script inserting into `assets/locales/zh-CN/schema/settings.json` became real newlines, splitting the JSON string (seen once, 2026-11-24, root cause unknown). Insert schema keys with the Edit tool, then run the schema test ([[constraints]]).

## UI

- White title bar in secondary windows with "Woho Dark Opaque" / "Woho Dark Translucent": `assets/themes/woho/woho.json` sets `title_bar.background` / `inactive_background` to `#00000000`, and a window root that paints nothing shows the white native surface. Fixed 2026-11-24 with `.bg(cx.theme().colors().background)` on the root `v_flex` of `SettingsWindow` (`crates/settings_ui/src/settings_ui.rs`). TODO: not verified visually. Rule: any window embedding `PlatformTitleBar` paints `colors().background` on its root ([[title-bar]]).
- Gray About window in the same two themes: its root painted `editor_background` (`#0a0a0a73`, 45% alpha) over the white native surface. Fixed 2026-12-22 (`dc1997d3`, `open_about_window` in `crates/woho/src/woho.rs`), checked with screenshots in both themes. Rule: every secondary window root paints `colors().background`, not `editor_background`, and its `WindowOptions` set `window_background: cx.theme().window_background_appearance()`.

## Adding settings

- Settings UI sections return fixed-size arrays (e.g. `fn chat_section() -> [SettingsPageItem; 17]` in `crates/settings_ui/src/page_data.rs`). A new `SettingItem` fails with `expected an array with a size of 17, found one with a size of 18`: bump the length.
- A new settings section is its own `fn <name>_section() -> [SettingsPageItem; N]` inside the page function, listed in that page's `concat_sections![...]`. Inserting items before another section's `SectionHeader(n!("..."))` puts them inside that section's function and breaks both array sizes (2026-12-15, `chat_box_controls_section`).
- A new settings enum shown as a dropdown also needs `.add_dropdown_renderer::<settings::YourEnum>()` in `crates/settings_ui/src/settings_ui.rs`, and each new variant label a `"Label" => tc!("setting value", "Label")` arm in `translated_setting_value` (`crates/settings_ui/src/components/dropdown.rs`) plus a `"setting value|Label"` key in zh-CN `strings/settings_ui.json`. Example: `AgentChatControlPlacement` (`Menu` existed, `Row` was added).
- A new `agent_chat` setting touches: `AgentChatSettingsContent` (`crates/settings_content/src/settings_content.rs`), `AgentChatSettings` (`crates/agent_chat/src/agent_chat_settings.rs`), `assets/settings/default.json`, `page_data.rs`, and zh-CN `schema/settings.json` + `strings/settings_ui.json` ([[constraints]]).
- A new worktree setting (`project.worktree.*`) touches: `WorktreeSettingsContent` (`crates/settings_content/src/project.rs`), the struct literal in `crates/settings/src/vscode_import.rs` (`worktree_settings_content`), `WorktreeSettings` + `from_settings` (`crates/worktree/src/worktree_settings.rs`), the struct literal in `crates/worktree/tests/integration/worktree_settings_tests.rs`, `assets/settings/default.json`, `page_data.rs` (`file_scan_section`), and the two zh-CN files. Example: `gitignored_repository_depth` (2026-12-15, [[git-nested-repositories]]).

## Unverified behavior

- Orphaned `claude.exe` after Woho exits on Windows (`kill_on_drop` only). See [[current-state]] for the other items never run against the real CLI.
