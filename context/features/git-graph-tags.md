---
type: feature
status: active
area: git_ui
tags: [git-graph, git, tags, context-menu]
---

# Git Graph: Add Tag

Right-click a commit in the Git Graph → **Add Tag…** creates a tag on that commit, optionally pushing it. Added 2026-12-04 (`9d07238c`), user-verified in the dev app.

## Behavior

- Entry sits under **Cherry-pick**, shown only when the menu comes from the Git Graph (`CommitContextMenuSource::GitGraph`), not the Git Panel's commit menu.
- Opens `CreateTagModal` (`crates/git_ui/src/commit_context_menu.rs`): tag name field + **Push to remote** checkbox. Enter confirms, Esc cancels; empty name does nothing.
- Creates a lightweight tag: `git tag <name> <sha>`. Failure → "Failed to create tag" prompt.
- Push (if checked): `GitPanel::push_tag` (`crates/git_ui/src/git_panel.rs`) pushes `refs/tags/<name>:refs/tags/<name>` through the existing `Repository::push`, so remote picker (auto-picks when only one remote), askpass and error toasts are the same as the Push button. Success toast reuses the "Pushed {branch} to {remote}" string with a plain toast (no "Create Pull Request" button, unlike branch pushes).
- `get_remote` in `git_panel.rs` takes the repository as a parameter, so the tag is pushed from the graph's repository, not the panel's active one.

## Backend

- New git operation `create_tag(name, commit)` across all layers; see the checklist in [[architecture]] ("Adding a git operation"). Proto: `GitCreateTag` = 498 in `zed.proto`.
- `FakeGitRepository::create_tag` is `unimplemented!()` (like `merge`/`cherry_pick`): no tests cover it.

## Not done

- Annotated tags / tag message.
- Entry in the Git Panel commit menu.
- TODO: not checked whether the graph shows the new tag badge without a manual refresh.
