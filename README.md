<div align="center">
  <img src="crates/woho/resources/app-icon.png" alt="Woho" width="128">
  <h1>Woho</h1>
  <p>The fast, native code editor and agent workspace.</p>
  <p>Written in Rust. Batteries included.</p>
  <p><a href="#download"><strong>Download</strong></a></p>
</div>

---

Woho is a fast, native code editor written in Rust, with a clean, modern design and coding agents built in. Woho grew out of Wu, whose name comes from [wu wei](https://en.wikipedia.org/wiki/Wu_wei): effortless action. It is a hard fork of [dstrml/wu](https://github.com/dstrml/wu), itself a fork of [Zed](https://github.com/zed-industries/zed), and is developed independently by [Sander972](https://github.com/Sander972) as a standalone project.

## Features

- ⚡ **Native and fast.** No Electron or webviews. Renders on the GPU.
- 🍃 **Lightweight.** Lower memory footprint than VS Code and Zed. See [benchmarks](https://github.com/Sander972/woho/blob/main/docs/memory-benchmark.md).
- 👾 **Coding agents included.** Built-in support for Claude Code, Codex, OpenCode, and Antigravity.
- ✨ **Beautiful by default.** Clean, modern look with a delightful UX.
- 🤫 **Completely private.** No account or telemetry. Woho never sends your usage data anywhere.

## Download

On macOS and Linux, run:

```sh
curl -fsSL https://raw.githubusercontent.com/Sander972/woho/main/script/install.sh | sh
```

For Windows, download the [installer](https://github.com/Sander972/woho/releases/latest/download/Woho-x86_64.exe).

<details>
<summary>Or install manually</summary>

- [macOS (Apple Silicon)](https://github.com/Sander972/woho/releases/latest/download/Woho-aarch64.dmg)
- [macOS (Intel)](https://github.com/Sander972/woho/releases/latest/download/Woho-x86_64.dmg)
- [Windows x86-64](https://github.com/Sander972/woho/releases/latest/download/Woho-x86_64.exe)
- [Linux x86-64](https://github.com/Sander972/woho/releases/latest/download/woho-linux-x86_64.tar.gz)
- [Linux AArch64](https://github.com/Sander972/woho/releases/latest/download/woho-linux-aarch64.tar.gz)

See [INSTALL.md](https://github.com/Sander972/woho/blob/main/docs/INSTALL.md) for more.
</details>

---

![Woho screenshot](docs/screenshot.png)

## Docs

See the [docs](docs/README.md).

## Building

Woho builds the same way Zed does. See the [Zed development docs](https://zed.dev/docs/development).

## Licensing

Woho is licensed under GPL-3.0-or-later with Apache-2.0 components where marked. See [LICENSE-GPL](./LICENSE-GPL) and [LICENSE-APACHE](./LICENSE-APACHE).

- Copyright © Zed Industries, Inc. (original Zed code)
- Copyright © Farshed / [dstrml](https://github.com/dstrml) (original Wu code)
- Copyright © 2026 Sander972 (modifications and additions in this fork)

All modifications and additions made in this fork are released under the same licenses as the code they belong to: GPL-3.0-or-later, or Apache-2.0 for components marked as such. The full history of who changed what is in the git log.

## Acknowledgements

A big thank you to [dstrml](https://github.com/dstrml) for creating Wu and for all the hard work that went into it. This fork builds directly on that work.

Thanks also to the Zed team for building an excellent editor and releasing it as open source. Woho would not exist without their work.
