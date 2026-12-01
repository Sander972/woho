<p align="center"><a href="README.md">English</a> | 中文</p>

<div align="center">
  <img src="crates/wu/resources/app-icon.png" alt="Wu" width="128">
  <h1>Wu</h1>
  <p>快速的原生代码编辑器和智能体工作区。</p>
  <p>用 Rust 编写，开箱即用。</p>
  <p><a href="#下载"><strong>下载</strong></a></p>
</div>

---

Wu 是一款用 Rust 编写的快速原生代码编辑器，界面简洁现代，并内置了编程智能体。名字来自[无为](https://zh.wikipedia.org/wiki/无为)：不费力的行动。Wu 是 [dstrml/wu](https://github.com/dstrml/wu) 的硬分支（后者本身是 [Zed](https://github.com/zed-industries/zed) 的分支），现在由 [Sander972](https://github.com/Sander972) 独立开发。

## 功能

- ⚡ **原生、快速。** 不用 Electron，也没有网页视图。使用 GPU 渲染。
- 🍃 **轻量。** 占用的内存比 VS Code 和 Zed 都少。查看[测试结果](https://github.com/dstrml/wu/blob/main/docs/memory-benchmark.md)。
- 👾 **内置编程智能体。** 直接支持 Claude Code、Codex、OpenCode 和 Antigravity。
- ✨ **默认就好看。** 外观简洁现代，用起来也顺手。
- 🤫 **完全私密。** 无需账号，没有遥测。Wu 从不把你的使用数据发送到任何地方。

## 下载

在 macOS 和 Linux 上运行：

```sh
curl -fsSL https://wu.dstrml.org/install.sh | sh
```

Windows 用户请下载[安装程序](https://github.com/dstrml/wu/releases/latest/download/Wu-x86_64.exe)。

<details>
<summary>或者手动安装</summary>

- [macOS（Apple 芯片）](https://github.com/dstrml/wu/releases/latest/download/Wu-aarch64.dmg)
- [macOS（Intel 芯片）](https://github.com/dstrml/wu/releases/latest/download/Wu-x86_64.dmg)
- [Windows x86-64](https://github.com/dstrml/wu/releases/latest/download/Wu-x86_64.exe)
- [Linux x86-64](https://github.com/dstrml/wu/releases/latest/download/wu-linux-x86_64.tar.gz)
- [Linux AArch64](https://github.com/dstrml/wu/releases/latest/download/wu-linux-aarch64.tar.gz)

更多内容请看 [INSTALL.md](https://github.com/dstrml/wu/blob/main/docs/INSTALL.md)。
</details>

---

![Wu 截图](https://wu.dstrml.org/screenshot.png)

## 文档

请看[文档](https://wu.dstrml.org/zh/)。

## 构建

Wu 的构建方式和 Zed 一样。请看 [Zed 开发文档](https://zed.dev/docs/development)。

## 许可证

Wu 采用 GPL-3.0-or-later 许可证，标注的部分采用 Apache-2.0。请看 [LICENSE-GPL](./LICENSE-GPL) 和 [LICENSE-APACHE](./LICENSE-APACHE)。

- 版权所有 © Zed Industries, Inc.（Zed 原始代码）
- 版权所有 © Farshed / [dstrml](https://github.com/dstrml)（Wu 原始代码）
- 版权所有 © 2026 Sander972（本分支中的修改和新增内容）

本分支中的所有修改和新增内容都采用与其所属代码相同的许可证发布：GPL-3.0-or-later，标注的组件采用 Apache-2.0。谁改了什么，完整记录都在 git 历史中。

## 致谢

非常感谢 [dstrml](https://github.com/dstrml) 创造了 Wu，并为它付出了大量心血。本分支正是建立在这些工作之上。

也感谢 Zed 团队打造了这样出色的编辑器，并把它开源。没有他们的工作，就不会有 Wu。
