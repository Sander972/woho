Follows **v1.5.0-v2** (`74d86c5`). This release renames the app from **Wu** to **Woho** and makes it a standalone project, a hard fork of [dstrml/wu](https://github.com/dstrml/wu) (which itself builds on Zed). Woho has its own name, config folders and installer, so it installs next to an existing Wu instead of replacing it. Besides the rename, it brings two small changes to the Claude Code chat: the Thinking switch now follows your Claude Code settings, and prompt suggestions are off by default.

## ✨ What's new

### Wu is now Woho
- **New name everywhere:** the app, window titles, icons, the bundled theme, the command line tool (`woho`), the Linux package and the Windows installer.
- **Standalone project.** All repo, issue and auto-update links now point to [github.com/Sander972/woho](https://github.com/Sander972/woho). Links to existing dstrml/wu issues, PRs and commits are kept, as are the credits to dstrml and the Zed team.
- **Installs side by side with Wu.** Woho uses its own config and data folders and its own Windows installer IDs, so your Wu install and settings are left untouched. See *Upgrade notes* below for moving your settings over.
- The README now describes Woho as a hard fork and carries copyright lines for the original authors and for this fork, under the same licenses. Sander972 is the publisher in the Windows exe metadata, installer, AppX manifest and Flatpak.

### Claude Code chat
- **The Thinking switch follows your Claude Code settings.** If you never touched the switch in the model picker, it now shows what Claude Code will actually do: off when `alwaysThinkingEnabled` is `false` in `~/.claude/settings.json`, on otherwise. Woho no longer forces thinking on over that setting. A choice you make in the picker still wins.
- **Prompt suggestions are off by default.** Turn `agent_chat.prompt_suggestions` back on to see Claude's suggested next prompt in the empty chat box.

## ⚙️ Changed settings

All under `agent_chat`.

| Setting | Default | Description |
|---|---|---|
| `prompt_suggestions` | `false` (was `true`) | Show Claude's suggested next prompt; `Tab` accepts it |

## 🛠️ Build and packaging
- **Windows:** the stable installer is now named with its version, e.g. `Woho-x86_64-stable-1.5.1.exe`.
- **Linux:** the `.deb` installs under `/opt/woho` (or `/opt/woho-<channel>`) with `/usr/bin/woho`. `install.sh` is now served from the repo: `curl -fsSL https://raw.githubusercontent.com/Sander972/woho/main/script/install.sh | sh`.
- App and bundle ID is now `io.github.sander972.Woho`. The AppX manifest uses the correct publisher hash for `CN=Sander972` (the old one was inherited from Zed and never matched).
- Crates renamed to `woho`, `woho_actions` and `woho_env_vars`; developer environment variables now start with `WOHO_`.
- The website and the Chinese README were removed. The docs page now lives in `docs/README.md`. The Chinese UI translation is unchanged.

## ⚠️ Upgrade notes
- **Woho starts with fresh settings.** Your Wu settings, keymap and themes are not migrated. To keep them, copy them from the old folder to the new one:
  - Windows: `%APPDATA%\Wu` → `%APPDATA%\Woho` (data: `%LOCALAPPDATA%\Wu` → `%LOCALAPPDATA%\Woho`)
  - Linux: `~/.config/wu` → `~/.config/woho` (data: `$XDG_DATA_HOME/wu` → `$XDG_DATA_HOME/woho`)
  - macOS: `~/.config/wu` → `~/.config/woho` (data: `~/Library/Application Support/Wu` → `~/Library/Application Support/Woho`)
- **Project settings moved from `.wu/` to `.woho/`.** Rename the folder in your projects to keep project settings, tasks and debug configs.
- **Links use `woho://`** instead of `wu://` (for example `woho://agent/open?...` and `woho://agent/install-plugin?...`).
- **Terminal `claude` sees the IDE as "Woho"** in `/ide`.
- **Remote and WSL servers** use `~/.woho_server` and `~/.woho_wsl_server` on the host, so the first connection installs a fresh server.
- **Prompt suggestions** are now off unless you set `prompt_suggestions` to `true`.
- **Thinking** now starts off in the picker if your Claude Code settings have `alwaysThinkingEnabled: false`. This reverses the 1.5.0-v2 behaviour.
- Wu stays installed. Uninstall it separately once you've moved your settings.

**Full diff:** `Sander972/woho@v1.5.0-v2...v1.5.1`, 579 files changed (+2,618 / −8,444, mostly the removed website).
