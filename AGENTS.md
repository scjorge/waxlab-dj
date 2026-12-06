# WaxLab DJ — instructions for AI agents

All project instructions live in **[CLAUDE.md](CLAUDE.md)**. Read it in full before any change: it
applies to every agent (Codex, Cursor, Copilot, Gemini, Claude…), not only to Claude. This file is
only a pointer, so the rules exist in one place and never drift apart.

What CLAUDE.md covers, in short:

- **Product premise:** never lose, corrupt or wrongly overwrite a user's file. Disk access only
  through `waxlab-fs`, formats and processes only through `waxlab-media`.
- **Architecture:** ports and adapters; dependencies point inward; the typed frontend/backend
  contract (`ts-rs`, `client/src/generated/protocol.ts`, never edited by hand).
- **Layout and design:** tokens in `client/src/style/tokens.scss` (its header is the design
  system), components in `client/src/components/ui/` (gallery at `/ui-gallery`), the rules in
  the "Layout" section, and why in `docs/decisions/001-layout-system.md`.
- **How to change the app:** spec first for features that touch user files, ADRs for
  architecture decisions, failing test first for bugs, no duplication, file size limits.
- **What the build blocks:** ESLint layout rules, the layout and visual Playwright tests, clippy
  guards, architecture tests and CI on Windows, macOS and Linux. Do not work around them: fix
  the code.
- **Build, tests and test isolation:** the exact commands, and never touching the user's real
  data, settings or drives.
