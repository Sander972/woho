---
type: decision
status: accepted
area: repo
tags: [fork, rename, licensing, branding]
---

# ADR-001: Hard fork of dstrml/wu, renamed to Woho

Decided 2026-12-01. Wu (dstrml/wu, itself a Zed fork) became the standalone project **Woho**, maintained by Sander972 at https://github.com/Sander972/woho (not a GitHub fork). Credit rules: [[constraints]].

## Decision

- Git history kept as is (no squash, no author rewrite). The old GitHub fork was detached from dstrml's fork network.
- Name "Woho" chosen by the user. "woo" was rejected: an existing HTTP server uses it, it's slang for pseudoscience, and it sounds like Wu.
- **Clean break for user data:** Woho uses its own config/data folders (`~/.config/woho`, `%APPDATA%\Woho`, `.woho/`), with no migration from Wu. Woho installs side by side with Wu.
- Identifiers: bundle/app ID `io.github.sander972.Woho`, AppX `CN=Sander972` (publisher hash `zv396bnrnyk7p`), new Windows installer AppIds (stable `269920DB-A670-4CA7-A202-9D843E33F67E`, dev `D5B79137-FDF6-4400-8159-122ABCC29FB0`).
- Everything was renamed, including the changelog and plans. Links to existing dstrml/wu issues, PRs and commits were kept.
- The website (`website/`, wu.dstrml.org) and the Chinese README were removed. Docs live in `docs/README.md`; `install.sh` and the screenshot are served from the repo (raw.githubusercontent). Chinese UI translations (`assets/locales/zh-CN`) stay.
- Auto-update reads releases from `Sander972/woho`. The `origin` (Sander972/wu) and `upstream` (dstrml/wu) remotes were removed; `woho` is the only remote ([[upstream-sync]]).
- Version bumped to 1.5.1 for the first Woho builds.

## Consequences

- Upstream fixes from dstrml/wu now need the `upstream` remote re-added by hand ([[upstream-sync]]).
- TODO: the app icon, logo and `docs/screenshot.png` still show Wu branding.
- TODO: `docs/README.md` "Not included" still lists dev containers, though a `dev_container` crate exists.
