# Woho Docs

This page covers what is specific to Woho. Woho shares its editor core with Zed, so for settings, key bindings, languages, extensions, tasks, debugging, and remote development, the [Zed documentation](https://zed.dev/docs) applies to Woho as well.

## Getting started

Download Woho for your platform and follow the [install guide](./INSTALL.md).

| | |
|---|---|
| Command line | `woho` |
| Settings (macOS, Linux) | `~/.config/woho` |
| Settings (Windows) | `%APPDATA%\Woho` |
| App data (macOS) | `~/Library/Application Support/Woho` |
| Project settings | `.woho/` |

## Agent Chat

Chat with Claude Code, Codex, OpenCode or Antigravity inside Woho. It uses the command line tools you already have installed and signed in, so there are no API keys and no Woho account.

- **Start a chat** from the agent icon in the activity bar. Continue Saved Chat picks up one you started in the terminal.
- **Type** `/` for commands, `@` to mention a file and `$` for a skill. Paste or drop images to attach them.
- **Send while it works** and your message waits in a queue. You can edit it or use it to steer the current turn.
- **Dictate** with `Cmd-D` (`Ctrl-D` on Windows and Linux). It runs on your machine and needs macOS 14 or later with Apple Silicon, Linux or Windows.
- **The model picker** sets the model, effort, Ultracode, fast mode and permissions. In settings, Chat Box Controls moves any of them out of the menu into their own button next to it. The rings show context and plan usage.
- **Chats** can be pinned, forked and renamed. Subagents open in their own tabs.

Notifications, auto-compact, Claude in Chrome, hiding agents and turning Agent Chat off are on the Agent Chat page in settings.

## Workspace

- The activity bar on the side switches between the project, git, outline, search, debug, and agent panels. The panels dock on the left by default, and `activity_bar.icon_size` sets the icon size.
- The `+` button in the editor and terminal tab strips sits after the last tab and opens a new file or terminal directly, with no menu.
- `Cmd-W` / `Ctrl-W` only closes editor tabs, never a side panel.

## Extensions

Woho installs extensions from the Zed extension registry, and they work in Woho without changes.

## Privacy

Woho has no account, no telemetry, and no crash reporting. It never sends your usage data anywhere. Agent Chat only talks to the providers behind the tools you use.

## Not included

- Collaboration: channels, calls, screen sharing, and shared projects.
- Vim and Helix modes.
- Dev containers.
- The REPL and the journal.

If a setting or key binding in the Zed docs belongs to one of these, it has no effect in Woho.

## Coming from Zed or Wu

Woho, Wu and Zed can be installed side by side. They keep separate settings, so copy your `settings.json` and `keymap.json` from `~/.config/zed` or `~/.config/wu` to `~/.config/woho` if you want the same setup.

## License

Woho is distributed under GPL-3.0-or-later, with Apache-2.0 components where marked.
