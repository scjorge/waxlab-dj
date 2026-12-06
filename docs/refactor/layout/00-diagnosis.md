# Diagnosis: the layout before the refactor

Measured on 2026-12-05 at commit `e03f76b` (`develop`). Re-measure in Phase 7 with the same
commands.

## What went wrong, and why nothing caught it

The Edit export dialog (`components/edit/EditExportDialog.vue` + `EditExportOptions.vue`, commit
`0e953ca`) shipped broken:

- **Horizontal scroll:** the body measured `scrollWidth` 1110 px for `clientWidth` 534 px. Cause:
  Quasar's `q-col-gutter-*` and `q-gutter-*` classes work with negative margins on the container;
  inside a body with `overflow-y: auto` (which turns `overflow-x` into `auto` too) those margins
  became sideways scroll. A long monospace path without `min-width: 0` widened it further.
- **Huge buttons:** `q-btn-toggle … spread` inside a gutter grid stretched each segment to ~56 px
  tall and cut the labels ("Whole arrangement" → "hole arrangement").
- **Why it passed every check:** vue-tsc, ESLint, vitest and the Playwright flow only test types and
  behavior. `visual.spec.ts` screenshots the main screens, but **no dialog**. Nobody looked at a
  screenshot before the commit.

Fixed in `e03f76b` with a CSS grid, `gap`, compact toggles and `min-width: 0`.

## What exists today

- **`client/src/style/tokens.scss`** already defines a design system in comments and CSS variables:
  fonts (`--font-ui`, `--font-mono`), a type scale (`--fs-2xs` … `--fs-xl`), a spacing scale
  (`--space-1` … `--space-7`: 2 / 4 / 8 / 12 / 16 / 24 / 32 px), radii, and rules for buttons and
  text case. **Nothing enforces it**: no lint, no test, and new code (the export dialog) didn't use
  it. It has no tokens for control height, dialog widths or form gaps.
- **Shared components that already set a pattern** (CLAUDE.md, "No repetition"): `ToolRunSetup`,
  `ToolProfileFooter`, `QtToolProgress`, `QtToolLog`, `HelpRow` / `HelpOpt` / `HelpKey`. None of
  them covers the dialog frame, a form grid or a segmented toggle.
- **Quasar 2** via `@quasar/vite-plugin`, variables in `src/style/quasar.scss`, global styles in
  `src/style/app.scss`.
- **ESLint** (`client/eslint.config.js`): `flat/essential` of `eslint-plugin-vue` 10, no layout rule.
  The plugin has the rules this plan needs: `vue/no-restricted-html-elements`,
  `vue/no-restricted-class`, `vue/no-restricted-static-attribute`, `vue/no-restricted-syntax`.
- **Playwright** (`client/e2e/`): flows against the release binary with an isolated `HOME`;
  `visual.spec.ts` has baselines of 11 screens, kept on macOS only (skipped on CI and other OSes).

## Numbers

| Measure | Value | Command (from `client/src`) |
|---|---|---|
| Files with a `<q-dialog>` | 29 | `grep -rl "<q-dialog" . \| wc -l` |
| Distinct dialog widths | 9 (380, 420, 440, 460, 570, 640, 650, 720, 780 px) | inventory below |
| Dialogs sized with `min-width` (grow with content) | 14 of the 16 that set a dialog width | inventory below |
| `q-gutter-*` / `q-col-gutter-*` uses | 127 (`q-gutter-xs` 43, `sm` 35, `x` 32, `y` 15, `md` 2) | `grep -rho "q-col-gutter-[a-z]*\|q-gutter-[a-z-]*" . \| sort \| uniq -c` |
| Inline `style="…"` attributes in `.vue` files | 714 | `grep -rl "style=" . \| grep "\.vue$" \| xargs grep -oh "style=['\"][^'\"]*['\"]" \| wc -l` |
| Files with a `q-card` | 49 | `grep -rl "q-card" . \| grep -c vue` |
| Dialogs with a visual baseline | 0 | `client/e2e/visual.spec.ts` |

## Inventory of dialogs

Size: the `--dialog-*` token the dialog gets when migrated (Phase 1, task 1.1); decided with the user in
Phase 1 for the dialogs that fit no size at first (see its notes). Some widths come from the card's scoped CSS, not only from
inline styles. Status: ⬜ not migrated · 🔄 in progress · ✅ on `components/ui/` and out of the baselines.
"Batch" is the Phase 5 batch that moves it (`R` = reference, Phase 3). Width and gutters as of
`e03f76b`. Update the status column when a dialog is migrated.

| File | Lines | Width today | Size | Gutters | `q-btn-toggle` | Batch | Status |
|---|---|---|---|---|---|---|---|
| `components/edit/EditExportDialog.vue` (+ `EditExportOptions.vue`) | 129 (+205) | 460 (fixed) | md | 0 | 2 (+2) | R | ✅ |
| `components/quicktag/tools/QtAnalyzerDialog.vue` | 197 | min 440, max 90vw | md | 1 | 0 | 5.1 | ✅ |
| `components/quicktag/tools/QtAutoTagDialog.vue` | 217 | min 440 | md | 2 | 0 | 5.1 | ✅ |
| `components/quicktag/tools/QtBatchConvertDialog.vue` | 193 | min 440, max 90vw | md | 1 | 0 | 5.1 | ✅ |
| `components/quicktag/tools/QtConvertDialog.vue` | 110 | min 440 | md | 1 | 0 | 5.1 | ✅ |
| `components/quicktag/tools/QtLoudnessDialog.vue` | 201 | min 440, max 90vw | md | 1 | 0 | 5.1 | ✅ |
| `components/quicktag/tools/QtRenameDialog.vue` | 230 | min 440, max 90vw | md | 1 | 0 | 5.1 | ✅ |
| `components/quicktag/tools/QtRepairDialog.vue` | 96 | min 460, max 90vw | md | 2 | 0 | 5.1 | ✅ |
| `components/playlists/PlaylistNodeDialog.vue` | 131 | min 380 | sm | 2 | 0 | 5.2 | ✅ |
| `components/playlists/SmartRulesDialog.vue` | 141 | min 640, max 92vw | lg | 3 | 0 | 5.2 | ✅ |
| `components/DiscoveryPlaylistTreeDialog.vue` | 176 | min 420, max 90vw | sm | 1 | 0 | 5.2 | ✅ |
| `components/DiscoveryTrackPickerDialog.vue` | 235 | 720, max 94vw | xl | 5 | 0 | 5.2 | ✅ |
| `components/SimilarTracksDialog.vue` | 564 | — (inner flex) | xl | 6 | 1 | 5.2 | ✅ |
| `components/Settings.vue` | 538 | max 513 (inner) | lg (was md: see 5.3 notes) | 0 | 0 | 5.3 | ✅ |
| `components/TagEditorDialog.vue` | 598 | max 513 (inner) | xl (was md: see 5.3 notes) | 0 | 0 | 5.3 | ✅ |
| `components/ManualTag.vue` | 417 | min 650, min-height 50vh | lg | 0 | 0 | — unreachable (Phase 0): deleted in 5.6 | ✅ |
| `components/PlatformsRepo.vue` | 149 | min 570 | lg | 0 | 0 | 5.3 | ✅ |
| `components/StreamPlatform.vue` | 555 | min 760; min 640, max 800 | xl (two cards: 760, 640–800) | 5 | 0 | 5.3 | ✅ |
| `components/ExitDialog.vue` | 104 | min 380 | sm | 1 | 0 | 5.4 | ✅ |
| `components/ImagePickerDialog.vue` | 132 | 980, max 94vw (CSS) | 2xl | 0 | 0 | 5.4 | ✅ |
| `components/SpectrogramDialog.vue` | 81 | min 780, max 92vw | xl | 0 | 1 | 5.4 | ✅ |
| `components/Keybind.vue` | 122 | — | sm | 0 | 0 | 5.4 | ✅ |
| `components/HelpButton.vue` | 136 | — | 2xl | 0 | 0 | 5.4 | ✅ |
| `components/DevTools.vue` | 173 | 900 (CSS) | 2xl | 0 | 0 | 5.4 | ✅ |
| `App.vue` (min-size / update dialogs) | 593 | 438 (min size); 484 (update: min 400, max 520) | sm (min size), md (update) | 2 | 0 | 5.5 | ✅ |
| `views/Library.vue` (dialogs inside the view) | 542 | 660 (folder picker) | lg | 10 | 0 | 5.5 | ✅ |
| `views/Autotagger.vue` (dialogs inside the view) | 350 | 700 (CLI dialog) | lg | 2 | 0 | 5.5 | ✅ |
| `views/AudioFeatures.vue` (dialogs inside the view) | 271 | max 725 (page) | — | 0 | 0 | — unreachable (Phase 0): deleted in 5.6 | ✅ |
| `views/QuickTag.vue` (dialogs inside the view) | 224 | 288 (note) | sm | 0 | 0 | 5.5 | ✅ |

The views in batch 5.5 contain dialogs *and* page layout: Phase 5 moves only their dialogs, Phase 6
their page layout. Their widths were measured in Phase 0 (card width with the test data) and
snapped to the nearest size: Autotagger's CLI dialog (700) and Library's folder picker (660) to
`lg`. "Unreachable": no user can open the dialog in the app today (Phase 0 notes); Phase 5 deletes
or rewires it, as the user decides.

| Measure (Phase 0) | Value |
|---|---|
| Dialogs a test opens (`client/e2e/dialogs.ts`) | 28 of 30 recipes (2 unreachable in the app) |
| Dialogs with a visual baseline | 7 |
| Dialogs the layout probe flags (`layout-report.json`) | 2 (sideways scroll in the embedded explorer's breadcrumbs) |

## Problems, in order of risk

1. **Overflow inside scrolling areas** (the bug above): any gutter class or long unbreakable text
   inside an `overflow: auto` body. Silent until someone opens the dialog with the right content.
2. **Widths chosen per dialog**: 9 widths, most with `min-width`, so a long label or path widens
   the dialog past the screen on small windows.
3. **Stretched or oversized controls**: `spread`, `q-btn-toggle` without a height, inputs of mixed
   density (`dense` here, not there) in the same form.
4. **Inline styles** (714): one-off numbers instead of tokens, invisible to any check.
5. **No screenshot of any dialog** in the tests, so none of the above shows up in review.
