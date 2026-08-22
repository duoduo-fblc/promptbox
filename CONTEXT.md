# PromptBox Context

## Product Essence

PromptBox is a local-first, cross-platform desktop prompt manager built around one core experience:

> A useful prompt should be one keystroke away.

PromptBox is not primarily a prompt archive or content website. It is a prompt launcher: users press a global shortcut, search or browse the right prompt, copy it to the clipboard, and continue working in ChatGPT, Claude, Gemini, Doubao, Kimi, DeepSeek, Qwen, Wenxin, Codex, Claude Code, or any other AI workflow.

The product should feel fast, tasteful, and calm: Raycast speed with Linear polish.

## Long-Term Goal

PromptBox should become a convenient prompt management and calling layer for AI users across industries.

The long-term audience includes researchers, students, lawyers, developers, writers, operators, educators, and other professionals who rely on reusable prompts across multiple AI tools.

The project also has three founder goals:

- Serve as a strong first open-source project and career signal.
- Earn GitHub visibility through a useful, polished, contributor-friendly product.
- Leave room for future paid advanced features without locking away the personal local core.

## First Wedge

The first sharp wedge is researchers, PhD students, SCI writers, and AI-heavy knowledge workers.

This wedge is based on a real founder pain:

- Useful prompts for academic polishing, rewriting, summarization, translation, and literature work are often scattered across notes, browser tabs, and AI conversations.
- Switching between AI platforms makes prompt reuse annoying.
- Saved prompts are often hard to find at the moment they are needed.

PromptBox should first make this workflow feel obviously better, then expand to other professional domains.

## v0.1.0 Product Principle

v0.1.0 should prove that quick prompt calling is valuable.

The core success standard:

- A user can call, search, and copy a prompt within 3 seconds.
- A user can create and reuse their first prompt within 1 minute.
- A new user can try the product immediately through starter prompts.
- All user data stays local by default and can be imported/exported.

v0.1.0 should not try to become a marketplace, AI assistant, sync service, browser extension, or team collaboration product.

## Target Platforms

PromptBox is cross-platform in direction, but Windows-first in v0.1.0.

The implementation should avoid choices that block future macOS and Linux support.

## Technology Direction

Default stack:

- Tauri
- React
- TypeScript
- SQLite for local data

Rust should stay thin at first and focus on desktop capabilities such as global shortcuts, clipboard access, tray behavior, local files, and SQLite commands.

## Current Architecture And File Layout

This layout is the current default for v0.1.0, not a permanent constraint. If a future issue requires a different structure, propose the change explicitly, explain why the current layout no longer fits, and update this section in the same change.

PromptBox uses a feature-oriented frontend structure plus a thin Tauri backend.

Frontend:

- `src/app/`: application shell, top-level composition, routing or view switching.
- `src/features/quick-panel/`: Quick Panel UI and behavior.
- `src/features/prompt-library/`: core prompt domain model, repository interface, starter prompts, search, ranking, and the Library Window UI for creating, editing, and duplicating prompts. The UI remains here because it is currently coupled to the local prompt-library client; extract `src/features/library/` only when it gains independent behavior.
- `src/features/settings/`: Settings UI.
- `src/features/import-export/`: JSON import/export behavior.
- `src/features/i18n/`: language setup and locale dictionaries.
- `src/shared/ui/`: reusable UI components that are not specific to one feature.
- `src/shared/testing/`: shared test helpers.

Tauri/Rust:

- `src-tauri/src/commands/`: Tauri commands exposed to the frontend.
- `src-tauri/src/db/`: SQLite setup, migrations, and database access.
- `src-tauri/src/tray/`: tray lifecycle behavior.

## Core v0.1.0 Experience

### Quick Panel

The Quick Panel is the primary experience.

- Opened with a global shortcut.
- Default shortcut: `Alt+Q`, chosen for single-hand quick access.
- The shortcut must be configurable in Settings.
- Search is the central interaction.
- Results show both user prompts and built-in starter prompts.
- A read-only preview appears on the right when space allows.
- Pressing `Enter` copies the selected prompt to the clipboard.
- After successful copy, PromptBox closes the panel and shows a lightweight copied confirmation.
- If copying fails, keep the panel open and show the error.

When there is no search query, the Quick Panel should show:

- Favorites
- Recently Used
- Starter Prompts

### Library Window

The Library Window is separate from the Quick Panel.

It supports:

- Viewing all prompts.
- Creating prompts.
- Editing user prompts.
- Deleting user prompts with confirmation.
- Managing categories lightly.
- Opening Settings.

The Library Window must not make the Quick Panel feel heavy.

## v0.1.0 Feature Scope

Included:

- Global shortcut quick panel.
- Copy prompt to clipboard.
- User-created prompts.
- Built-in starter prompts.
- Search across title, description, category, tags, platforms, language, notes, and content.
- Content full-text matching with lower ranking weight.
- One category per prompt.
- Multiple tags per prompt.
- Favorites.
- Recently used metadata.
- Usage count metadata.
- Custom categories.
- JSON import/export.
- Local SQLite storage.
- Tray app behavior.
- Settings page.
- English and Simplified Chinese UI.

Excluded from v0.1.0:

- Accounts.
- Cloud sync.
- Billing.
- Teams.
- Browser extension.
- AI-powered recommendation.
- AI prompt generation or rewriting.
- Prompt variables/placeholders.
- Version history.
- Trash/soft delete.
- Large prompt marketplace.
- Rich text editor.

## Prompt Data Model

The v0.1.0 model should remain lightweight while leaving room for future features.

Core fields:

- `id`
- `title`
- `content`
- `description`
- `categoryId`
- `tags`
- `source`: `user` or `built-in`
- `language`
- `platforms`
- `notes`
- `favorite`
- `useCount`
- `createdAt`
- `updatedAt`
- `lastUsedAt`

Built-in prompt duplication should preserve origin information:

- `originId`

Future fields may support variables, platform-specific variants, community metadata, sync metadata, and version history.

## Built-In Starter Prompts

v0.1.0 should include 20-30 original starter prompts across 4-6 high-frequency scenarios.

Suggested scenarios:

- Academic / SCI writing
- Coding / debugging
- General writing
- Summarization
- Translation
- Career / job search

Starter prompts:

- Must be original, not copied from the internet.
- Should be high quality and practical.
- Should be marked as `built-in`.
- Should be read-only.
- Can be duplicated into My Prompts and then edited.
- Do not need to exist as strict English/Chinese pairs.
- Should include a `language` field.
- May include optional `platforms` for model fit.

Future direction:

- Build a strong Chinese Prompt Library for domestic AI models such as Doubao, Kimi, Tongyi/Qwen, Wenxin, and DeepSeek.
- Accept community prompt contributions only with clear source and license information.

## Search And Ranking

Search should support:

- Title
- Description
- Category
- Tags
- Platforms
- Language
- Notes
- Prompt content

Content matches should have lower weight than title, tag, category, and description matches.

Ranking principles:

- Favorite matches rank higher.
- Strong title/tag/category matches rank high.
- My Prompts get a light source boost.
- Built-in exact matches can still outrank weaker user prompt matches.
- Recent usage and use count can improve ranking.
- Content-only matches rank lower.

## Categories And Tags

Each prompt has one category and may have multiple tags.

v0.1.0 supports user-defined categories, but category management should remain lightweight.

Rules:

- Users can create categories when creating or editing prompts.
- Users can rename and delete categories.
- Deleting a category moves its prompts to `Uncategorized`.
- Tags are primarily for search and lightweight filtering.
- Do not build a complex tag management page in v0.1.0.

## Settings

v0.1.0 Settings should stay minimal.

General:

- Global shortcut
- Launch at startup
- Language: English / Simplified Chinese
- Theme: System / Light / Dark

Data:

- Export prompts
- Import prompts
- Open data location

About:

- Version
- GitHub link
- License

Launch at startup is off by default. After the first successful copy, PromptBox may show a light suggestion to enable it.

## Desktop Behavior

PromptBox should be a tray-resident app.

Rules:

- Register the global shortcut on startup.
- Closing the main window hides it to tray rather than quitting.
- Tray menu includes Open PromptBox, Settings, and Quit.
- On quit, release global shortcuts and close database connections cleanly.
- If global shortcut registration fails, explain the conflict and let the user change it.

## Editing Experience

Prompt content is plain text.

The editor should be Markdown-friendly, but not a rich text editor.

v0.1.0 should support a comfortable multiline editing experience without complex toolbars.

## Content Boundaries

PromptBox does not inspect, upload, or judge the user's private local prompts.

Official built-in prompts and public community prompt content should stay professional and avoid content that clearly encourages illegal activity, deception, academic misconduct, or bypassing safety systems.

For sensitive domains such as legal, medical, and academic work, official prompts should use careful framing and optional notes. Prefer language such as:

- Improve clarity.
- Preserve meaning.
- Rewrite for natural academic tone.
- Assist with drafting.
- Organize information.
- Review for consistency.

Avoid official wording that markets evasion, cheating, or bypassing detection.

## Open Source And Commercial Boundary

The personal local core should remain free and open source.

Free open-source core:

- Global shortcut prompt calling.
- Local prompt management.
- Search.
- Categories and tags.
- Built-in starter prompts.
- Clipboard copy.
- Import/export.
- Local SQLite data.

Potential future paid features:

- Cross-device sync.
- Cloud backup.
- Team libraries.
- Community template subscriptions.
- AI prompt recommendation or improvement.
- Advanced variable workflows.
- Professional industry prompt packs.

The commercial model should not undermine trust in the local-first open-source core.

## Design Language

PromptBox should feel:

- Fast.
- Quiet.
- Keyboard-first.
- Premium but not decorative.
- Professional but not cold.

Design principles:

- Search is the hero.
- Keep density useful but not crowded.
- Use clear typography.
- Avoid large decorative cards.
- Avoid heavy gradients and visual noise.
- Support light and dark themes.
- Use short, subtle motion.
- Make common workflows feel immediate.

## Glossary

**Prompt**

A reusable text instruction that a user copies into an AI tool.

**My Prompt**

A prompt created or duplicated by the user. It is editable and belongs to the user's local library.

**Built-In Prompt**

A read-only starter prompt shipped with PromptBox.

**Starter Prompt**

A small, curated built-in prompt intended to help new users experience PromptBox immediately.

**Quick Panel**

The Raycast/Spotlight-style panel opened by global shortcut for searching, previewing, and copying prompts.

**Library Window**

The full management window for creating, editing, deleting, importing, exporting, and configuring PromptBox.

**Prompt Library**

The combined searchable set of My Prompts and Built-In Prompts.

**Chinese Prompt Library**

A future prompt library direction focused on Chinese users and domestic AI models.

**Local-First**

The product stores user data locally by default and does not require an account or cloud service for core personal use.
