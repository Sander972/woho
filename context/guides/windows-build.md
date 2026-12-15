---
type: guide
area: build
tags: [windows, build, inno-setup]
---

# Windows build: fast checks

Ways to verify build/installer changes without a full `build-stable.ps1` run (~35 min). Pitfalls: [[known-issues]].

`build-stable.ps1` writes `target/Woho-x86_64-stable-<version>.exe` (version read from `crates/woho/Cargo.toml`), e.g. `Woho-x86_64-stable-1.5.1.exe`. Run it with pwsh 7: `"$LOCALAPPDATA/Microsoft/WindowsApps/pwsh.exe" -NoProfile -ExecutionPolicy Bypass -File build-stable.ps1`.

## Linker flags go in `build.rs`, not `.cargo/config.toml`

- Changing `rustflags` invalidates every crate (full ~18 min rebuild). A `cargo:rustc-link-arg=...` in the binary's `build.rs` only re-runs that build script and relinks.
- In build scripts, check the target with `std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")`; `cfg!(...)` there describes the host.

## Debug build to preview UI changes

```sh
cargo build -p woho
./target/debug/woho.exe .
```

- ~11 min from a mostly empty cache (e.g. right after `cargo trim`).
- The debug process shows as lowercase `woho.exe` in `tasklist`, the installed app as `Woho.exe`.
- `cargo run -p woho` works too (~3-4 min incremental). `Error: could not find zed-cli from any of: bin/woho.exe, ./cli.exe` is harmless in debug builds (fatal only with `ZED_BUNDLE`). The dev window can open behind the installed app.
- If the installed Woho is running, the debug `woho.exe <folder>` may exit at once and the folder opens in the installed app instead (seen 2026-12-14: only `AppData\Local\Programs\Woho\Woho.exe` left in `Get-Process`, so the change under test was not loaded). Close the installed app first, then run `./target/debug/woho.exe <folder>`. TODO: conflict? The line above says the dev window opens behind the installed app; probably depends on whether a window was already open. Not confirmed. Data point 2026-12-15: `cargo run -p woho` (no folder, no `--user-data-dir`) with the installed `Woho.exe` running kept its own debug window (title: the last workspace) until the user closed it.
- From Claude's Bash tool, run `cargo run -p woho` with `run_in_background` and a long `timeout` (max 7200000 ms): the default 30-min background limit killed the dev app on 2026-12-03, after a 13.5 min build (incremental after `cargo check -p agent_chat`), so the window only stayed open ~17 min.
- The debug exe is locked while it runs: close the dev window before rebuilding.

## Release channel

- `script/bundle-windows.ps1 -Channel dev|stable` (`-c`); without it the channel comes from `crates/woho/RELEASE_CHANNEL`.
- The parameter has `[ValidateSet('dev', 'stable')]` and is lowercased: `ValidateSet` ignores case, but `ReleaseChannel::from_str` only accepts lowercase, and a capitalized value builds a `woho.exe` that panics at startup.
- `remote_server` (`target/woho-remote-server-windows-<arch>.gz`) is built only with `-RemoteServer` (`-r`); `build-dev.ps1`/`build-stable.ps1` forward it. Same opt-in on `script/bundle-linux --remote-server` ([[linux-build]]) and `script/bundle-mac -r`; `release.yml` passes them.

## Syntax-check bundle scripts without building

```sh
bash -n script/bundle-linux && bash -n script/bundle-mac
pwsh -NoProfile -Command '$t=$null;$e=$null; [System.Management.Automation.Language.Parser]::ParseFile("script/bundle-windows.ps1",[ref]$t,[ref]$e) | Out-Null; $e.Count'
```

The pwsh one prints the parse error count (`0` = OK); `$t`/`$e` must be initialized or `[ref]` fails.

## Rebuild one package with the bundle's cache

Same flags as `script/bundle-windows.ps1`, so the existing `target/x86_64-pc-windows-msvc/release` cache is reused:

```sh
cargo --config .cargo/bundle-config.toml build --release --package woho --target x86_64-pc-windows-msvc
cargo --config .cargo/bundle-config.toml build --release --features stable --no-default-features --package explorer_command_injector --target x86_64-pc-windows-msvc
cargo --config .cargo/bundle-config.toml build --release --package remote_server --target x86_64-pc-windows-msvc
```

## Recompile the installer only

Reuses the staged `inno/x86_64/` from a previous bundle. Copy the edited `zed.iss` / `messages/*.isl` there first. From Git Bash, `MSYS_NO_PATHCONV=1` is required or the `/d...` args get mangled ("You may not specify more than one script filename"):

```sh
cp crates/woho/resources/windows/zed.iss inno/x86_64/zed.iss
cp crates/woho/resources/windows/messages/*.isl inno/x86_64/messages/
MSYS_NO_PATHCONV=1 "/c/Program Files (x86)/Inno Setup 6/ISCC.exe" 'C:\path\to\woho\inno\x86_64\zed.iss' \
  '/dAppId={{269920DB-A670-4CA7-A202-9D843E33F67E}' /dAppIconName=app-icon '/dShellNameShort=&Woho' \
  "/dOutputDir=$(cygpath -w "$TEMP/isccout")" /dAppxFullName=Sander972.Woho_1.0.0.0_neutral__zv396bnrnyk7p \
  /dAppDisplayName=Woho /dAppExeName=Woho /dAppName=Woho /dAppUserId=Sander972.Woho /dAppSetupName=Woho-x86_64 \
  /dAppMutex=Woho-Editor-Stable-Instance-Mutex '/dSourceDir=C:\path\to\woho' /dRegValueName=Woho \
  /dOldAppId=2DB0DA96-CA55-49BB-AF4F-64AF36A86712 '/dResourcesDir=C:\path\to\woho\inno\x86_64' /dVersion=1.5.1
```

Write to a temp `OutputDir` so the real `target/Woho-x86_64.exe` is not overwritten.
