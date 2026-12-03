---
type: decision
status: accepted
area: settings
tags: [defaults, fonts, default-json, onboarding]
---

# ADR-005: Default settings follow the maintainer's config; editor font per platform

Decided 2026-12-03. The user asked to align `assets/settings/default.json` with their own `%APPDATA%\Woho\settings.json`.

## Decision

- Defaults mirror the maintainer's config: dark theme/icon theme (`mode: "dark"`), `ui_font_size` 16, title bar menus on and onboarding banner off, status bar worktree/cursor buttons off, debugger and outline panel buttons off. In Agent Chat, only Claude Code is on (Codex/OpenCode/Antigravity off), Claude in Chrome, dictation, Saved Messages button and `prevent_idle_sleep` are off, the move-to-panel button and the new-chat shortcut are on, and `auto_compact_limit` is 400000. Commit `077947c5`.
- **Exception: `session.trust_all_worktrees` stays `false`**, even though the maintainer has it on. The first-run introduction window lets each user choose it. Commit `dd6a4011`.
- Editor font: `"buffer_font_family": "Inconsolata"` globally, with `"Consolas"` in the `"windows"` platform override of `default.json`. Commits `dd6a4011`, `f47f4c0d`.
- Rejected: bundling Consolas. It is a Microsoft font and its license forbids redistribution. Inconsolata (SIL OFL 1.1) is a free font designed to look like it.

## Consequences

- Inconsolata v3.000 static TTFs (normal width, ExtraLight to Black) plus `OFL.txt` live in `assets/fonts/inconsolata/`, from the `googlefonts/Inconsolata` release `fonts_ttf.zip`. They are embedded on every platform (~870 KB), Windows included.
- Inconsolata has no italic face; italic text is synthesized or shown upright.
- The minimap and SVG rendering still hardcode "JetBrains Mono" (`crates/editor/src/editor.rs`, `crates/gpui/src/svg_renderer.rs`), which stays bundled.
- How the mechanisms work: [[architecture]] (platform overrides, font loading). Bundled fonts must be redistributable: [[constraints]].
