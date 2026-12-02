---
type: known-issues
area: build
tags: [windows, build, linker, inno-setup]
---

# Known issues

Windows build pitfalls and their workarounds. Procedures live in [[windows-build]].

## New shell scripts lose the exec bit on Windows

- Symptom: a `.sh` created on Windows is committed as `100644` and won't run directly on Linux/macOS.
- Fix: `git add --chmod=+x <file>`, check with `git ls-files -s <file>` (`100755`). A later `git reset` on the untracked file drops the mode, so stage it last. Seen on 2026-11-25 with `build-dev.sh` / `build-stable.sh` ([[linux-build]]).

## Checking for CRLF from Git Bash gives false negatives

- `grep -c $'\r' <file>` in Git Bash reported `0` for files that do have CRLF (2026-12-01). Check from WSL instead: `head -1 <file> | od -c` inside `wsl.exe -d Ubuntu-26.04 -- bash -c '...'`. Why it matters: [[linux-build]].

## `$VARS` inside `wsl.exe ... bash -lc '...'` from Git Bash

- In compound commands like `f=~/x.deb; cp $f /mnt/e/...`, the variable came through empty (`cp: missing destination file operand`). Use literal paths in commands sent to WSL from Git Bash.

## `bundle-deb` prints a broken install hint with an absolute target dir

- With `CARGO_TARGET_DIR=$HOME/woho-target`, the final hint reads `sudo apt install .//home/...`. Only the message is wrong; the `.deb` is fine ([[linux-deb]]).

## Drive E: full stops builds and file writes

- Symptom: `failed to create directory target\debug\.fingerprint\...` with `Spazio su disco insufficiente. (os error 112)`, and editor writes fail with `ENOSPC`.
- Cause: `target/` grows unbounded across feature sets until E: has 0 bytes free.
- Fix: run `cargo trim` (user alias for `cargo sweep --maxsize 25GB`); on 2026-11-24 it freed ~67 GB. Next debug build is close to a full rebuild, see [[windows-build]].

## `Expand-Archive` extracts nothing when cargo runs under pwsh 7

- Symptom: `woho@1.5.0: Failed to copy conpty.dll ... (os error 3)` and the same for `OpenConsole.exe`. The `out/conpty/` dir exists but is empty; `conpty.nupkg.zip` is valid.
- Cause: `build-stable.ps1` runs `bundle-windows.ps1` under `pwsh` 7, and `crates/woho/build.rs` spawned Windows PowerShell 5.1 `Expand-Archive`, which exited 0 without writing files.
- Fix (2026-11-24): `crates/woho/build.rs` extracts with `tar -xf <zip> -C <dir>` (System32 bsdtar reads .zip; Rust's `Command` resolves System32 before PATH, so Git's GNU tar is not picked).
- Impact was dev-only: `bundle-windows.ps1` `DownloadConpty` fetches conpty for the installer on its own.

## LNK4217 flood when linking `woho` / `remote_server`

- `wasm_*` / `wasmtime_*` "defined in wasmtime_c_api ... imported by libtree_sitter": tree-sitter's C code declares the wasmtime C API `dllimport` while wasmtime is linked statically. Harmless.
- Silenced with `cargo:rustc-link-arg=/IGNORE:4217` in `crates/woho/build.rs` (msvc block) and `crates/remote_server/build.rs`.
- TODO: `remote_server` fix not yet verified by a rebuild.

## LNK4104 in `explorer_command_injector`

- `export of symbol 'DllGetClassObject' should be PRIVATE` comes from the rustc-generated `lib.def`. Harmless.
- Silenced with `/IGNORE:4104` in `crates/explorer_command_injector/build.rs` (verified).

## Inno Setup Chinese messages drift

- After an Inno Setup upgrade, `Default.zh-cn.isl` produces "not recognized" / "has not been defined for the simplifiedChinese language" warnings.
- Fix: replace `crates/woho/resources/windows/messages/Default.zh-cn.isl` with the official file (now official, not `Unofficial/`): `https://raw.githubusercontent.com/jrsoftware/issrc/main/Files/Languages/ChineseSimplified.isl`. It is not shipped in the local Inno install. Synced for Inno 6.7.3 on 2026-11-24.
- `[UninstallRun]` entries need `RunOnceId` or ISCC warns.

## White title bar in secondary windows with Woho Dark Opaque / Translucent

- Symptom: the settings window title bar (min/max/close row) is white while the rest follows the dark theme.
- Cause: `assets/themes/woho/woho.json` sets `title_bar.background` and `title_bar.inactive_background` to `#00000000` for "Woho Dark Opaque" and "Woho Dark Translucent". `PlatformTitleBar` paints that transparent color, so whatever is behind it shows. The main window's root paints the theme `background`; a window root that paints nothing shows the white native surface.
- Fix (2026-11-24): `.bg(cx.theme().colors().background)` on the root `v_flex` in `impl Render for SettingsWindow` (`crates/settings_ui/src/settings_ui.rs`). TODO: not verified visually in the running app.
- Rule: any new window that embeds `PlatformTitleBar` must paint `colors().background` on its root. See [[title-bar]].

## `\n` escapes turn into real newlines when inserting zh-CN schema keys via a Python heredoc

- Symptom: a line inserted into `assets/locales/zh-CN/schema/settings.json` by a `python - <<'EOF'` script (Bash tool), written with `\n` in the Python source, landed in the file with real line breaks, splitting the JSON string across lines.
- Fix: insert or repair schema keys with the Edit tool, then run `cargo test -p settings --lib test_schema_descriptions_are_translated_to_simplified_chinese`. Rules: [[constraints]].
- TODO: root cause unknown (seen once on 2026-11-24), possibly the shell/tool layer unescaping backslashes.

## Flaky `send_now_shows_the_message_and_queue_order_survives_idle`

- Symptom: `cargo test -p agent_chat --lib` fails at the second `run_until` (`session.rs`, waiting for the "Hello" reply after the wedged `scenario:interrupt` run is killed); `run_until` gives up after 500 × 10 ms.
- Fails about 2 of 3 full runs on unchanged `main` (2026-12-01), passes alone: `cargo test -p agent_chat --lib send_now_shows_the_message`. Load-dependent (Git-bash fake claude spawn + kill grace). Not caused by code changes; don't bisect it.

## Existing failures that block checks (2026-12-01)

- `./script/clippy -p agent_harness` (and any crate depending on it) fails on `redundant clone` at `crates/agent_harness/src/usage.rs:172`.
- `cargo test -p settings --lib test_schema_descriptions_are_translated_to_simplified_chinese` fails: the zh-CN key for the `lsp` tasks description still says "Wu language extension tasks" where the source now says "Woho". Leftover of the rename.
- TODO: fix both in a separate change.

## Tests that read the user's Claude settings

- `agent_harness` code that reads `claude_config_dir()` (e.g. the model catalog's thinking default) sees the runner's real `~/.claude/settings.json` unless `CLAUDE_CONFIG_DIR` is set. `crates/agent_harness/tests/claude_models.rs` points it at an empty temp dir once (`OnceLock`) in `fixture()`; `agent_chat` tests set it in `new_store`.
