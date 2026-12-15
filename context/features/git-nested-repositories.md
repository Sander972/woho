---
type: feature
status: active
area: git_ui
tags: [git, worktree, git-panel, repositories, umbrella-repo]
---

# Git: nested repos in gitignored folders + repo status slots

Umbrella checkouts (e.g. a workspace repo whose `.gitignore` lists the service repos cloned inside it) now show every sub-repo in the Git Panel's **Repositories** section. Each row shows fixed-position status slots. Added 2026-12-14, user-verified in the dev app (detection). Uncommitted as of 2026-12-15.

## Detection (`crates/worktree/src/worktree.rs`)

- Before: gitignored dirs are never scanned, so a `.git` inside them was never found.
- `BackgroundScanner::is_ignored_repository(abs_path, entry)`: ignored, not external, `track_git_repositories`, within `gitignored_repository_depth`, and `<dir>/.git` exists. Such dirs are scanned anyway in `scan_dir` (local `ignored_repositories` set, bypasses `should_scan_directory`) and in `reload_entries_for_paths` (FS events), both only while `scanning_enabled`.
- Setting `gitignored_repository_depth` (worktree settings, default 2): max `RelPath` component count + 1, so 2 = repos directly inside the root folder, 3 = also e.g. `service/library` (a repo the service gitignores); below 2 = off. Same counting as `file_scan_depth`. Description warns that higher values slow scanning and can list repos from build/dependency folders. Decided 2026-12-15 (user: "scan only 2 levels (root+1) by default, parametrize it with a warning"); it also stops expanding `build/_deps/*-src` from adding repos.
- Only the repo dir's top level and its `.git` load; its children keep `IgnoreStack::all()`, so files stay `is_ignored` and subdirs (e.g. `node_modules`) stay `UnloadedDir`. Cheap: one extra `stat` per ignored dir within the depth.
- A repo is only found when its parent folder is loaded: a repo inside an unexpanded ignored non-repo folder (e.g. `services/a`, depth 3) appears only once that folder is expanded.
- `git init` / `git clone` into an existing unloaded ignored dir: `process_events` normally drops events under unloaded dirs; a `.git` path under an unloaded ignored dir within the depth now reloads that dir (`unloaded_repository_dirs`, appended to both `events` and `relative_paths`, which `reload_entries_for_paths` zips by index). Likely not on Linux: inotify doesn't watch unloaded dirs, so no event arrives. Not verified.
- Consistent with `test_repo_exclude_applies_within_nested_repos` (outer ignore rules still govern nested repo files).
- Tests: `test_repository_in_gitignored_dir*`, `test_repository_created_in_unloaded_gitignored_dir` (`crates/worktree/tests/integration/worktree_tests.rs`).

## Repository row slots (`render_repository_row`, `crates/git_ui/src/git_panel.rs`)

- Four slots, each `min_w(rems(2.25))`, right-aligned. **User requirement: always the same spot; an empty slot keeps its space.**
- Order: ⚠ conflicts (`Warning`, `Color::Error`) · ✎ changed files (`Pencil`, `GitSummary::count`) · ↓ behind · ↑ ahead.
- Ahead slot shows `ExpandUp` (no number) when the branch has no upstream or its upstream is `Gone`. Gone always shows it; no upstream only if the repo has `remote_origin_url`/`remote_upstream_url` (the snapshot knows no other remote names, so a repo whose only remote is e.g. `woho` shows nothing; `shortcut:` comment in code).
- Tooltip: `Tooltip::with_meta(status, None, path)`, status like "16 changed · 1 untracked · 2 to pull · 1 to push", "No changes" when clean. zh-CN keys in `assets/locales/zh-CN/strings/git_ui.json`.
- No staged count: `StatusCode::Renamed` counts as unchanged in `TrackedSummary`, so it would be wrong.
- ↓/↑ come from local remote-tracking refs: only as fresh as the last Fetch.
- 4-digit counts widen the slot and misalign that row.

## Decisions

- 2026-12-14: user first asked for a VS Code-style stacked panel (all repos' changes + a commit box per repo), then scoped to the scanner fix only; after seeing it, accepted the existing Repositories section + one active repo ("i'm ok with this visualization"). Stacked panel not planned; `git_panel.rs` (~17k lines) assumes one `active_repository` (~157 uses).
- Badge layout picked: option A, VS Code status-bar style (local count + ↓/↑, breakdown in tooltip), over one badge per status (B).

## Not done

- Slots have no test (layout only); `./script/clippy -p git_ui` blocked by the pre-existing `agent_harness` lint ([[known-issues]]).
- Not run: `project` / full `git_ui` test suites with the scanner change; dev app not run after the 2026-12-15 review fixes.
- Unpublished-branch indicator misses repos whose only remote isn't `origin`/`upstream` (e.g. this repo's `woho`). Proper fix: expose all remote names on `RepositorySnapshot` in `git_store`.
- Late `git init` detection unverified on real file systems, likely broken on Linux (see Detection).
