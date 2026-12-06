# Phase 6: Screens, panels and inline styles

**Status:** 🔄 (done locally, waiting for CI on the 3 systems) · **Size:** L · **Depends on:** Phase 5

## Goal

Bring the screens and side panels onto the same system: spacing from the tokens, no negative-margin
gutters in scrolling areas, and the 714 inline `style` attributes down to the ones that are truly
dynamic (computed widths, drag positions, colors from data). Then widen the lint rules from dialogs
to every component.

## Scope

- `client/src/views/` and `client/src/components/**` outside `components/ui/`.
- `client/eslint.config.js` and `client/layout-baseline.json`: the rules apply to every file.
- Not in scope: the Help pages' text (they already share `Help*` components) and canvases
  (`editRender.ts`, `deckRender.ts`), which draw pixels on purpose.

## Tasks

- [x] **6.1 Measure and sort**: list the inline styles per file (command in
      [00-diagnosis.md](../00-diagnosis.md)), classify each as *static* (a fixed number: must go)
      or *dynamic* (bound to data, like `:style='{ width: sidebarWidth + "px" }'`: may stay).
      Record the counts per file in the notes; that list drives 6.2–6.4.
- [x] **6.2 Tool screens** (`Converter`, `Loudness`, `Analyzer`, `Renamer`, `Autotagger`) and their shared `components/tools/`: page width and section spacing from
      tokens; forms on `WlFormGrid`; toggles on `WlSegmented`.
- [x] **6.3 Library, Playlists, Discovery, Stream**: toolbars and side panels; `q-gutter-*` only
      where nothing scrolls; static inline styles out.
- [x] **6.4 Edit and the player**: `components/edit/*` panels (inspector, toolbar, side explorer)
      and the player deck, keeping the dense look (`--control-h-sm`, `--fs-2xs`/`--fs-xs`).
- [x] **6.5 Widen the rules**: the gutter and inline-style rules of Phase 4 apply to every `.vue`
      file (gutters: only inside scrolling containers if a rule can tell, else everywhere with
      `q-gutter-*` allowed in a short, explicit list of toolbar files). Regenerate the baseline for
      the new scope; it must shrink to empty by the end of the phase.
- [x] **6.6 Screenshots and verification** per screen, as in Phase 5: before/after, differences
      explained, visual baselines updated on purpose.

## Done criteria

- [x] No static inline `style` with a size or spacing in `.vue` files (dynamic bindings allowed).
- [x] The layout rules apply to every component; the baseline is empty.
- [ ] Visual baselines of every screen updated on purpose with the differences recorded; all checks
      green on CI on the 3 systems.

## How to verify

README, "Verifying a change"; the e2e of each screen touched.

## Risks and rollback

- Screens are where users spend their time: small spacing changes are visible. Keep each screen
  its own commit, compare screenshots, and ask the user before any change that is more than
  snapping a number to the scale.
- Some inline styles are there to win over Quasar's specificity: moving them to scoped CSS may need
  `:deep`; test the screen at both window sizes.
- Rollback per screen commit.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
- 2026-12-06 — **6.1 done** (measure only, no code change). After Phase 5, over the `.vue`
  templates outside `components/ui/` (a script that reads each template; the old one-line grep
  also counted `:style`):
  - **514 static `style=` attributes in 99 files, 179 of them with a pixel size, spacing, offset
    or font size** (the ones that must go); the other 335 are colours, `flex`, `overflow`,
    `cursor`, `white-space` or token values (`var(--…)`), which the rule allows.
  - **118 `:style` bindings**, almost all dynamic (drag widths, colours from data, computed
    offsets). But **20 are constant strings in disguise**, like
    `:style='"max-width: 513px; margin-top: 21px"'` (AutotaggerAdvanced 6, AudioFeatures 4 (deleted since),
    Renamer 2, Loudness 2, AutotaggerTags 2, AutotaggerPlatformSpecific 2, SettingsGeneral 1,
    PlaylistDropZone 1): the Phase 4 rule only sees static `style`, so **6.5 must also flag a
    `:style` whose value is a string literal**.
  - The 20 files with the most pixel styles (pixel / all static / dynamic):

  | File | px | static | dynamic |
  |---|---|---|---|
  | `components/edit/EditClipInspector.vue` | 13 | 31 | 5 |
  | `views/Converter.vue` | 12 | 13 | 0 |
  | `views/Analyzer.vue` | 8 | 9 | 0 |
  | `components/player/PlayerTrackInfo.vue` | 7 | 21 | 2 |
  | `components/edit/EditProjectsHub.vue` | 7 | 19 | 0 |
  | `views/AudioFeatures.vue` (deleted since, 5.6) | 6 | 9 | 4 |
  | `views/Renamer.vue` | 6 | 9 | 2 |
  | `components/AutotaggerAdvanced.vue` | 6 | 8 | 6 |
  | `views/Loudness.vue` | 6 | 8 | 2 |
  | `components/player/PlayerDeckControls.vue` | 5 | 15 | 2 |
  | `App.vue` | 5 | 7 | 0 |
  | `components/quicktag/QtSearchBar.vue` | 5 | 6 | 0 |
  | `views/Explorer.vue` | 4 | 12 | 1 |
  | `components/edit/EditToolbar.vue` | 4 | 11 | 0 |
  | `components/StreamPlayerDock.vue` | 4 | 7 | 4 |
  | `components/playlists/PlaylistTrackTable.vue` | 4 | 6 | 10 |
  | `components/TransferDock.vue` | 3 | 23 | 0 |
  | `components/help/HelpTag.vue` | 3 | 18 | 0 |
  | `components/help/HelpRenamer.vue` | 3 | 7 | 0 |
  | `views/Autotagger.vue` | 3 | 5 | 0 |

  Most pixel styles repeat a few patterns: the `max-width: 513px` section lines with ad hoc
  margins (the same pattern `Settings` and the tag editor had, now `st-sep` / `te-sep`), fixed
  column widths in track rows, and icon / thumbnail sizes. A shared section-separator class (or
  `WlSection`) will remove most of the tool screens' share in 6.2.
- 2026-12-06 — **6.2–6.6 done locally** (one commit: the gutter conversion of 6.5 touched the files
  of every batch, so the batches could not be split cleanly). Before/after shots of every screen,
  its inner tabs and the Auto Tag steps, from the release binary of HEAD and of the change.
  - **6.2 Tool screens** (Converter, Loudness, Analyzer, Renamer, Repair, Autotagger and its
    panels, `ToolRunSetup`): the repeated numbers became tokens and classes (01-target.md,
    "Screen tokens"). `.custom-margin` was defined three times (28 px scoped in Converter and
    Analyzer, 35 px global in `Renamer.scss`, so Loudness and the tag editor got whichever had
    loaded): now one `wl-section-title`, 32 px. **Visible, on purpose (snapped to the scale):**
    section spacing 28–35 → 32 px; the lone fields and toggle rows 300 / 340 → 320 px (Converter
    and Loudness now match); the profile block of the Run tab 526 → 560 px; Auto Tag's tags step
    550 → 560 px; the section lines 513 → 512 px. Negative margins became
    `calc(-1 * var(--space-*))`. True one-offs (the similarity card, the advanced options column,
    the profile picker) went to scoped CSS with a comment.
  - **6.3 Library, Playlists, Discovery, Stream** and **6.4 Edit and the player**: no visible
    change. Menu widths and the icon column of menu items snapped to `--menu-*` / `--icon-slot`
    (seen only when a menu is open); table columns, readouts and other one-offs moved, with their
    values, to scoped CSS. A `q-menu` is teleported out of its component, so its rule
    (`.etb-menu`, Edit toolbar) is global.
  - The rest (App, Explorer, Quick Tag, Help, Settings, small components) the same way, so the
    rule could cover every file: **0 static pixel styles and 0 constant `:style` strings left**
    (179 + 20 in 6.1).
  - **6.5** `layout-rules.js`: the gutter and inline-pixel checks apply to every component, plus a
    new one for a constant `:style` (`style-literal`); the baseline has the new keys and is empty.
    **88 gutters converted** (`wl-gap-*`, `wl-gap-x|y-*`, `wl-stack-*`; the home cards and the
    Explorer help table, the two `q-col-gutter-*`, became a flex-wrap with Quasar's breakpoints and
    a grid). A gutter is not always neutral, and three cases kept the look only with a fix:
    a margin class on the same element beat the gutter's negative margin (`q-mt-md q-gutter-sm`:
    the children's 8 px showed) → `q-pt-*` / `q-pl-*` of the gutter's size, 14 rows (not on a
    block wrapper, whose child margin had collapsed into its own); a gutter inside a gutter
    (Explorer's panes, a Quick Tag progress row) → the outer gap 16 px / `q-pl-xs`; a child with
    its own margin (an Explorer toolbar separator) → `q-mr-xs`. The top bar's actions had
    `min-width: 88px` shrunk by the gutter's −4 px → 84 px, so the nav stays where it was.
    After the fixes every screen outside the tool screens is **pixel-identical** to HEAD (Explorer
    differs only in its temp path and file dates).
  - **6.6** Full Playwright 104 passed + visual: two baselines updated on purpose, `loudness`
    (toggle rows 300 → 320, spacing 35 → 32) and `dialog-tag-editor` (its Options title 35 → 32
    px moves what is under it up 3 px); the other tool screens stay under the 1% threshold.
