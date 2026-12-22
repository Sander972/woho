---
type: constraint
status: active
area: repo
tags: [i18n, formatting, workflow]
---

# Constraints

Rules that tests or the user enforce. Pitfalls and workarounds are in [[known-issues]].

## Every new user-facing string needs zh-CN text

- Settings UI strings (`n!(...)` titles, descriptions, section headers) go in `assets/locales/zh-CN/strings/settings_ui.json`. Enforced by `translation_tests::settings_ui_text_has_simplified_chinese` (`cargo test -p settings_ui --lib`).
- Settings schema doc comments (the `///` on `*SettingsContent` fields, including the `Default:` line) go in `assets/locales/zh-CN/schema/settings.json`, keyed by the exact rendered description. Enforced by `test_schema_descriptions_are_translated_to_simplified_chinese` (`cargo test -p settings --lib`), which also fails on stale keys.
- `t!(...)` strings go in the calling crate's file, `assets/locales/zh-CN/strings/<crate>.json` (for example `woho.json` for `crates/woho`). Each crate needs `use i18n::t;`.
- The files are key-sorted. Insert new keys in sorted position.
- "Sorted" is not plain codepoint order: re-sorting a whole file with `json.dumps(dict(sorted(...)))` reorders dozens of unrelated keys and turns `—` escapes into literals (2026-12-03). Insert each new line next to its neighbor key by text instead.
- The `Default:` line is part of the key: changing a setting's default (e.g. `/// Default: true` → `false`) means updating the zh-CN key and its `默认值：` text too.
- `strings/*.json` also fail on stale keys: `simplified_chinese_strings_are_complete_and_consistent` (`cargo test -p i18n`) reports every key no `t!`/`n!` call uses. When renaming a string (e.g. "Status Bar" → "Bottom Bar (Status Bar)"), delete the old key. Contextual `tc!("setting value", "X")` keys are stored as `"setting value|X"`, separate from plain `"X"`.

## Format only the files you touched

- Run `rustfmt --edition 2024 <file>`, not `cargo fmt -p <crate>`. The tree isn't rustfmt-clean, so `cargo fmt -p` reformats unrelated files (on 2026-11-24 it rewrote `pane.rs` and most of `settings_ui/src/page_data.rs`; it happened again the same day, touching `pane.rs`, `crates/woho/build.rs`, `crates/woho/src/reliability.rs`).
- `rustfmt <file>` also formats every out-of-line child module the file declares (`mod foo;`): on 2026-12-03 `rustfmt --edition 2024 --check crates/agent_chat/src/chat_view.rs` reported diffs in `chat_view/attachments.rs` and other submodules. For a parent module file, run with `--check` first and only write if the diff is limited to your lines; otherwise format your lines by hand.
- Even a single-file run can reorder imports you didn't touch: on 2026-12-04 `rustfmt --edition 2024 crates/git_ui/src/git_panel.rs` moved the `use woho_actions::{...}` block above `use workspace::...`. Check `git diff <file>` after formatting and move such hunks back by hand.
- Never run `rustfmt` on `crates/settings_ui/src/page_data.rs`, not even alone: on 2026-12-15 `rustfmt --edition 2024 crates/settings_ui/src/page_data.rs` rewrote ~900 unrelated lines. Format edits there by hand (restored with `git show HEAD:<file>` and re-applied the edit).
- TODO: conflict — on 2026-12-21 the user said rustfmt's reformatting of unrelated spots (in the file and its submodules) should be kept, not reverted, for readability; commit spillover in other files separately as `style(...)`. That contradicts the "format your lines by hand" / "move such hunks back" advice above. The `page_data.rs` ban presumably still stands. Confirm which rule wins and drop the other.
- If it slips: in auto mode `git checkout -- <file>` is denied by the classifier, so tell the user the exact revert command. (On 2026-12-21 it ran in auto mode, reverting `claude/catalog.rs` and `claude/normalize.rs`, so the classifier is not consistent.) In bypass-permissions mode it ran fine (2026-11-24, reverted `pane.rs`, `crates/woho/build.rs`, `crates/woho/src/reliability.rs` after the user said "fix all"). Only revert a file whose whole diff is formatting (check `git diff <file>` first).

## `release.yml` needs the remote-server artifacts

- The `bundle_mac`, `bundle_linux` and `bundle_windows` jobs upload `target/woho-remote-server-<os>-<arch>.gz` with `if-no-files-found: error`. Since the bundle scripts build `remote_server` only on request, CI must keep passing `-r` / `--remote-server` / `-RemoteServer`. Details: [[linux-build]], [[windows-build]].

## Keep the upstream copyright and credit

- Woho is a GPL hard fork ([[ADR-001-woho-hard-fork]]): the README credit to dstrml and Zed, the `Copyright © Zed Industries` / `Farshed` lines, and the `LegalCopyright` in `crates/windows_resources/src/windows_resources.rs` must stay. Add Sander972 next to them, never in place of them.
- Don't rewrite git history to change authors.

## Bundled fonts must be redistributable

- Only fonts with a license that allows shipping them (e.g. SIL OFL) go in `assets/fonts/`, each folder with its license file. Proprietary system fonts (e.g. Consolas) are set only through a platform override in `default.json`, never bundled. See [[ADR-005-default-settings-and-fonts]].

## Release asset names must match the auto-updater

- `crates/auto_update/src/auto_update.rs` downloads `Woho-<arch>.dmg`, `woho-linux-<arch>.tar.gz`, `Woho-<arch>.exe` and `woho-remote-server-<os>-<arch>.gz` from `v<version>` releases on Sander972/woho. Files from the local `build-*` wrappers carry `-stable`/`-dev` (and on Windows the version) suffixes: rename them back before attaching them to a GitHub release.
