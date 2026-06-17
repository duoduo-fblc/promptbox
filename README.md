# PromptBox

[中文版本](#promptbox-中文)

PromptBox is a local-first, cross-platform desktop prompt template manager for AI tools.

It helps you save, organize, search, and quickly copy reusable prompt templates for ChatGPT, Claude, Codex, Claude Code, Gemini, and other AI workflows.

PromptBox is intended to support Windows, macOS, and Linux in the long term.

## Project Status

PromptBox is in early development.

The first planned release is `v0.1.0`, focused on a small, useful local prompt library:

- Global shortcut to show or hide the app
- Create prompt templates
- Edit prompt templates
- Delete prompt templates
- Search prompt templates
- Copy prompt content
- Local storage

## Why PromptBox?

AI workflows often depend on prompts that are reused, refined, and shared across tools. PromptBox is designed to keep those prompts close at hand without requiring a cloud account or remote service.

The project is guided by a few principles:

- Local-first by default
- Fast access from anywhere on the desktop
- Simple prompt creation and editing
- Search that helps users find the right template quickly
- Cross-platform support over time
- Clear, beginner-friendly open-source development

## Planned Platform Support

PromptBox is planned as a desktop app for:

- Windows
- macOS
- Linux

Early development may focus on one platform first, but the project should avoid decisions that make long-term cross-platform support difficult.

## Version 0.1.0 Scope

The `v0.1.0` release should include only the core local prompt workflow:

1. Open or hide PromptBox with a global shortcut.
2. Create a prompt template.
3. Edit an existing prompt template.
4. Delete a prompt template.
5. Search saved templates.
6. Copy prompt content to the clipboard.
7. Store all data locally.

Features such as cloud sync, accounts, sharing, teams, marketplace integrations, browser extensions, and AI-assisted prompt generation are intentionally outside the first release.

## Development

PromptBox is being scaffolded as a Tauri, React, and TypeScript desktop app.

Install dependencies:

```bash
npm install
```

Run the web shell:

```bash
npm run dev
```

Run tests:

```bash
npm test
```

Build the web shell:

```bash
npm run build
```

Run the Tauri desktop shell:

```bash
npm run desktop:dev
```

The desktop command requires the Tauri system prerequisites for your operating system. On Windows, install Rust and the Microsoft C++ Build Tools before running the desktop shell.

## Documentation

- [Roadmap](ROADMAP.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [License](LICENSE)

## Contributing

Contributions are welcome. If you are new to open source, this project aims to keep issues, documentation, and pull requests approachable.

Before contributing, please read [CONTRIBUTING.md](CONTRIBUTING.md).

## License

PromptBox is released under the [MIT License](LICENSE).

---

# PromptBox 中文

PromptBox 是一个本地优先、跨平台的桌面端提示词模板管理工具，面向 ChatGPT、Claude、Codex、Claude Code、Gemini 以及其他 AI 工作流。

它可以帮助用户保存、整理、搜索并快速复制常用的提示词模板，让日常 AI 使用更加顺手。

PromptBox 长期计划支持 Windows、macOS 和 Linux。

## 项目状态

PromptBox 目前处于早期开发阶段。

首个计划版本是 `v0.1.0`，目标是先完成一个小而实用的本地提示词库：

- 使用全局快捷键显示或隐藏应用
- 创建提示词模板
- 编辑提示词模板
- 删除提示词模板
- 搜索提示词模板
- 复制提示词内容
- 本地存储

## 为什么做 PromptBox？

AI 工作流经常依赖可复用、可改进、可整理的提示词。PromptBox 的目标是把这些提示词放在用户本地，随时可用，而不是强制依赖云端账户或远程服务。

项目遵循以下原则：

- 默认本地优先
- 可以从桌面环境中快速打开和使用
- 简单地创建和编辑提示词
- 通过搜索快速找到需要的模板
- 长期支持跨平台
- 保持清晰、友好、适合新手参与的开源协作方式

## 计划支持的平台

PromptBox 计划作为桌面应用支持：

- Windows
- macOS
- Linux

早期开发可能会先专注于某一个平台，但项目在技术选型和架构设计上应尽量避免阻碍未来的跨平台支持。

## 版本 0.1.0 范围

`v0.1.0` 版本只包含最核心的本地提示词管理流程：

1. 使用全局快捷键打开或隐藏 PromptBox。
2. 创建一个提示词模板。
3. 编辑已有的提示词模板。
4. 删除提示词模板。
5. 搜索已保存的模板。
6. 将提示词内容复制到剪贴板。
7. 将所有数据保存在本地。

云同步、账户系统、分享、团队协作、模板市场、浏览器扩展、AI 辅助生成提示词等功能都不属于首个版本范围。

## 文档

- [路线图](ROADMAP.md)
- [更新日志](CHANGELOG.md)
- [贡献指南](CONTRIBUTING.md)
- [许可证](LICENSE)

## 参与贡献

欢迎参与贡献。无论你是刚开始接触开源，还是已经有丰富经验，都可以通过文档、反馈、测试、设计建议或代码来帮助 PromptBox。

贡献前请阅读 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 许可证

PromptBox 使用 [MIT License](LICENSE) 开源。
