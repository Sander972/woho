---
type: guide
area: repo
tags: [git, upstream, merge, cargo-lock]
---

# Syncing with upstream (dstrml/wu)

Since 2026-12-01 Woho is a standalone hard fork ([[ADR-001-woho-hard-fork]]): the only remote is `woho` (Sander972/woho), and the `upstream` remote was removed. To pull a fix from dstrml/wu, re-add it first with `git remote add upstream https://github.com/dstrml/wu`. Expect conflicts on every Wu→Woho renamed line. Merges go into local `main` with a merge commit, never pushed (the user pushes). Build checks: [[windows-build]].

## Procedure

```sh
git fetch upstream
git log --oneline main..upstream/main          # what is new
git merge --no-edit upstream/main
```

- Uncommitted edits in files upstream doesn't touch can stay in the working tree; the merge commit leaves them out. Check overlap first with `git diff --name-only main...upstream/main`.
- `upstream` also has `gh-pages`; only `main` is merged.

## `Cargo.lock` conflicts

On 2026-12-01 `Cargo.lock` was the only conflict (the fork's dependency upgrades vs upstream's dependency changes). Keep ours and let cargo reconcile it with the merged manifests:

```sh
git checkout --ours Cargo.lock
cargo metadata --format-version 1 > /dev/null   # adds/prunes packages to match the merged Cargo.toml files
git add Cargo.lock
```

- Spot-check that upstream's intended lockfile changes landed (e.g. a removed crate no longer appears: `grep -c '^name = "aws-lc' Cargo.lock`).

## Verify, then commit

```sh
cargo check -p woho    # ~4 min after an upstream merge (1m 22s after the rename, 2026-12-01)
git commit --no-edit
```
