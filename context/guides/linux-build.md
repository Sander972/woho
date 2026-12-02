---
type: guide
area: build
tags: [linux, build, bundle, release-channel]
---

# Linux build

How to build the Linux tarball for a given channel. Windows equivalents: [[windows-build]]. CI rules: [[constraints]].

## Wrappers

- `./build-dev.sh` / `./build-stable.sh` (repo root) run `script/bundle-linux --channel dev|stable "$@"`, then rename `target/release/woho-linux-<arch>.tar.gz` to `woho-linux-<arch>-<channel>.tar.gz`. They mirror `build-dev.ps1` / `build-stable.ps1`.
- The rename happens in the wrapper, not in `script/bundle-linux`, because `release.yml` uploads the unsuffixed name.
- Only the tarball gets the suffix; `target/woho-remote-server-linux-<arch>.gz` keeps its name (same as Windows).
- First real run: 2026-12-01 in WSL (Ubuntu 26.04), see below.

## Building from Windows in WSL

The Windows checkout has CRLF line endings (`core.autocrlf=true`), so bash fails with `env: 'bash'` when run from `/mnt/e/...`. Build from a clone inside WSL instead; it only sees **committed** changes:

```sh
git -c safe.directory='*' clone /mnt/c/path/to/woho ~/woho-src     # first time; later: cd ~/woho-src && git pull
cd ~/woho-src && CARGO_TARGET_DIR=$HOME/woho-target ./build-stable.sh
```

- Keep `CARGO_TARGET_DIR` on the WSL filesystem: it must not share the Windows `target/`.
- Dependencies: the user runs `./script/linux` once (sudo asks for a password, so Claude can't run it non-interactively). Distro: `Ubuntu-26.04`.
- `error: no such command: about` near the start is harmless: `script/generate-licenses` probes for `cargo-about`, then installs it.
- Output: `~/woho-target/release/woho-linux-x86_64-stable.tar.gz`; copy it to `/mnt/c/path/to/woho/target/`. For the `.deb`: [[linux-deb]]. Pitfalls: [[known-issues]].

## `script/bundle-linux` options

- `--channel dev|stable`: lowercased, anything else exits 1; default is `crates/woho/RELEASE_CHANNEL`. Exports `ZED_RELEASE_CHANNEL` and `RELEASE_CHANNEL`.
- `--remote-server`: also builds, strips, libssl-checks and gzips `remote_server`. Off by default since 2026-11-25; the IDE app (`woho` + `cli`) is always built.
- `--flatpak`: sets `ZED_BUNDLE_TYPE=flatpak`.

## Why `--channel` works without editing `RELEASE_CHANNEL`

- `crates/release_channel/build.rs` emits `cfg(__do_not_set_zed_release_channel)` when `ZED_RELEASE_CHANNEL` is set at compile time, and `compile_time_release_channel_name()` then reads that env var instead of `include_str!("../../woho/RELEASE_CHANNEL")`. So exporting it before `cargo build` bakes the channel in, and the tracked file stays untouched.
