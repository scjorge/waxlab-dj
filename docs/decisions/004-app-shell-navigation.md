# 004. App shell: a left sidebar instead of the top tabs

## Context

The app has grown to about fifteen screens. The header holds them as tabs: the ones that fit are
shown, the rest go into a "More" menu measured at runtime, and the tools get a second row of
sub-tabs. Where a screen lives depends on the window width, the active tab is hard to see, and
there is no room to show state (a sync pending, a job running) next to a screen. Background jobs,
transfers and settings are small icons squeezed on the right.

The redesign (`docs/redesign/plan.md`, section 4) takes its principles from DJ software with a
dense, fluid interface: one fixed navigation column, a thin top bar, the player as a dock and an
optional inspector on the right.

## Decision

- A **left sidebar** (`WlSidebar`, `WlSidebarGroup`, `WlNavItem` in `components/ui/`, wired in
  `components/app/AppSidebar.vue`) replaces the
  top tabs and the "More" menu (the tools keep their sub-tabs under the top bar). Its groups are
  **Library** (Collection, Tag, Playlists, Discovery, Explorer, Export & Sync), **Create** (Edit,
  Stream, Tools) and **Playlists** (the first top-level playlists, with colour and count; last,
  because it is the one group whose length varies). The items are data (`logic/shellNav.ts`).
- Each item can show state: a dot when something is pending, a small progress ring while a job
  runs. The sidebar collapses to icons only (64 px) on request, a choice kept in the settings, and
  starts collapsed in windows under 1280 px (opened by hand there, for the session).
- A **thin top bar** (52 px) holds the search that opens the command palette (`WlCommandPalette`,
  ⌘K / Ctrl+K: screens, playlists and actions; tracks and artists come with a backend search), the
  transfers and background jobs buttons, and the settings.
- The **player** becomes a dock at the bottom; screens may add a collapsible **inspector** on the
  right. Toasts move to the bottom right (`NOTIFY_POSITION` in `scripts/notify.ts`).
- **Routes do not change** (`#/library`, `#/tag`, `#/autotagger`…), so links, e2e tests and
  muscle memory keep working. Existing keyboard shortcuts are kept; ⌘K is new. The lock that
  disables navigation during a blocking task disables the sidebar items the same way.
- The shell lands as its own phase (phase 3 of the plan), after the tokens and components, behind
  e2e tests of navigation and shortcuts.

## Consequences

- `App.vue` loses the tab measuring code (`navMeasure`, `overflowNav`) and gets smaller; the
  header layout moves into the shell components.
- Every screen gets about 230 px less width when the sidebar is expanded. The layout is a Quasar
  `q-layout` in container mode beside the sidebar, which is rendered from the first paint so the
  layout never measures itself without it, and clips (`overflow: clip`) so nothing can scroll it
  sideways. The Quick Tag drawers' breakpoint drops by the sidebar's width (768 px of layout),
  and the player's control groups wrap to a second line when the deck is narrower than them.
- People used to the tabs have to relearn where things are; keeping the routes, the shortcuts
  and the same names softens it.
- `visual.spec.ts` baselines change for every screen at once in phase 3; they are updated on
  purpose, with before/after screenshots.
