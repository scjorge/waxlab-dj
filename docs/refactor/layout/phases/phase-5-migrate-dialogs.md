# Phase 5: Migrate every dialog

**Status:** ✅ (locally; CI pending) · **Size:** L · **Depends on:** Phase 4

## Goal

Move every dialog of the inventory ([00-diagnosis.md](../00-diagnosis.md)) onto `components/ui/`,
batch by batch, each batch leaving the baselines smaller and its dialogs enforced by the layout
spec. At the end no dialog is exempt from any layout rule.

## How to do one batch (the same steps every time)

1. Pick an open batch below; mark it 🔄 in the inventory (one session per batch; batches touch
   different files and may run in parallel).
2. **Before screenshots** of every dialog of the batch, in its main states, with `shotDialog`
   (outside the repo).
3. Migrate each dialog the way Phase 3 did (`WlDialog` with the size of the inventory, `WlFormGrid`,
   `WlSegmented`, `WlSection`, `WlPathText`, `WlSlider`). Shared pieces the batch already has
   (`QtToolProgress`, `QtToolLog`, `ToolRunSetup`…) stay; if they carry their own layout debt,
   fix them in the same batch.
4. **After screenshots**; compare. Allowed differences: the width snapped to its size token, the
   spacing snapped to the scale, controls at `--control-h`. Anything else is a bug or a decision
   for the user. Update the visual baselines on purpose.
5. Set `migrated: true` in `e2e/dialogs.ts`; run `node scripts/check-layout-baseline.mjs --update`
   to remove the batch's files from the baseline; mark them ✅ in the inventory.
6. Full verification (README); notes with the screenshots list, the differences, the baseline
   count before/after. One commit per batch (or per dialog, for the big ones).

## Tasks

- [x] **5.1 Quick Tag tool dialogs** (7, alike): `QtAnalyzerDialog`, `QtAutoTagDialog`,
      `QtBatchConvertDialog`, `QtConvertDialog`, `QtLoudnessDialog`, `QtRenameDialog`,
      `QtRepairDialog`. Expect a shared "tool dialog" shape; if all seven repeat it, one
      `QtToolDialog` wrapper over `WlDialog` (CLAUDE.md, "No repetition").
- [x] **5.2 Playlists and Discovery**: `PlaylistNodeDialog`, `SmartRulesDialog`,
      `DiscoveryPlaylistTreeDialog`, `DiscoveryTrackPickerDialog`, `SimilarTracksDialog`
      (the last one is big: one commit of its own).
- [x] **5.3 Settings and editors**: `Settings`, `TagEditorDialog`, `ManualTag`, `PlatformsRepo`,
      `StreamPlatform`. These are large forms: migrate section by section; `Settings` and
      `TagEditorDialog` are near the 600-line limit, so the migration should shrink them (run
      `node scripts/check-size.mjs --update` after).
- [x] **5.4 Small dialogs**: `ExitDialog`, `ImagePickerDialog`, `SpectrogramDialog`, `Keybind`,
      `HelpButton`, `DevTools`.
- [x] **5.5 Dialogs inside views and App**: the dialogs of `App.vue`, `views/Library.vue`,
      `views/Autotagger.vue`, `views/AudioFeatures.vue`, `views/QuickTag.vue`. Only the dialogs;
      the page layout of these views is Phase 6. Where a dialog is inline in a view, extract it to
      its own component first (also helps the size limits).
- [x] **5.6 Close the phase**: the `q-dialog` and `q-btn-toggle` entries of the baseline are empty;
      every registry entry is `migrated: true`; the layout spec fails on any dialog.

## Done criteria

- [x] Every row of the inventory is ✅.
- [x] The baseline has no file for the dialog rules (raw `q-dialog`, `q-btn-toggle`, gutters in
      dialogs, `spread`).
- [x] The layout spec runs enforced over every dialog at both sizes.
- [ ] Before/after screenshots and differences recorded per batch; all checks green on CI on the
      3 systems.

## How to verify

README, "Verifying a change"; `npx playwright test e2e/layout.spec.ts e2e/visual.spec.ts` and the
e2e of the screens the batch touches (`e2e/screens.spec.ts`, `e2e/smoke.spec.ts`).

## Risks and rollback

- Behavior hidden in the old markup (a `v-close-popup` on a button, a `@hide` handler, focus on
  open, Enter submitting): read every dialog's script before migrating; the e2e of the screen must
  still pass. `WlDialog` passes through the Quasar events it wraps.
- Many visual changes at once tire review: keep batches small, screenshots side by side.
- Each batch is one or a few commits; rollback is reverting them and re-adding the files to the
  baseline (the only time the baseline grows: say so in the notes).

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
- 2026-12-05 — **Batch 5.1 done** (the seven Quick Tag tool dialogs, one commit). Phase 4 still
  waits for CI; the batch was done locally on top of it.
  - All seven repeated the same frame (small primary title, a caption with the file or the track
    count, no close button, a body with `q-gutter-sm`, Close/Stop + Start): one
    `QtToolDialog.vue` over `WlDialog size='md'`. To keep that header, `WlDialog` gained a
    `title` slot and a `separator` prop (01-target §2 updated).
  - Fixed on the way: Auto Tag's status list (`q-gutter-y-xs` and an inline `max-height: 150px`)
    and Repair's counters (`q-gutter-x-md`) use `gap` and scoped CSS.
  - Before/after shots of the seven (scratch folder, outside the repo). Differences:
    - width: min 440 / 460 and growing with the content → 480 (`md`). The rename dialog grew to
      910 px to show a long preview path; it is now 480 and the preview uses `WlPathText`, which
      keeps the end of the path (the new file name) instead of the start;
    - the parts of the body are 12 px apart (`--section-gap`) instead of 8 (`q-gutter-sm`);
    - the footer has `WlDialog`'s padding (8 / 16 / 16) instead of Quasar's 8 all round.
  - `migrated: true` for the seven recipes; the probe reports nothing for them at both sizes.
    Baseline `dialog-qt-convert` updated on purpose.
  - `layout-baseline.json`: 87 → 66 exemptions (`--update`).
  - Full Playwright: 105 passed, 5 skipped, 1 failed once: `edit-export.spec.ts` found a second,
    empty seamless `q-dialog` on the page (`locator('.q-dialog')` strict mode). Three reruns pass;
    nothing in `src` makes a seamless dialog. Watched in the next runs.
- 2026-12-05 — **Batch 5.2, part 1** (`PlaylistNodeDialog`, `SmartRulesDialog`,
  `DiscoveryPlaylistTreeDialog`, `DiscoveryTrackPickerDialog`; `SimilarTracksDialog` follows in its
  own commit).
  - Playlist node → `sm`; the colour swatches use `gap` instead of `q-gutter-xs`.
  - Smart rules → `lg`; the match-mode select sits in `header-extra`, each rule is a grid
    (field 140 / operator 150 / value / max 110 / delete, the widths the inline styles had), the
    value spans the max column unless the operator is "between". The amber wand stays:
    `WlDialog` gained an `iconColor` prop (default `primary`). The body's own `max-height: 55vh`
    is gone: `WlDialog`'s body scrolls at `--dialog-max-h`.
  - The two Discovery pickers → `sm` / `xl`. Their headers (icon, title, close) and the
    "use current player track" button (`header-extra`) come from `WlDialog`; the actions use a
    `q-space` instead of `align="between"`. The list heights (360 / 380) stay fixed in scoped CSS,
    so the dialog doesn't jump while filtering.
  - Differences in the before/after shots: widths 380+ → 400, 420+ → 400 and 720 → 800; the
    Discovery pickers lose their own border lines and `bg-darker` (now the `bg-dark` of every
    dialog) and their title is `subtitle1` like the others.
  - `migrated: true` for the four recipes; the probe reports nothing at both sizes. Baselines
    `dialog-smart-rules` and `dialog-playlist-node` updated on purpose.
  - `layout-baseline.json`: 66 → 54 exemptions.
- 2026-12-05 — **Batch 5.2 done**: `SimilarTracksDialog` (its own commit).
  - `xl` (was 820 px, max 84vh, with its own scrolling body at 56vh: now `WlDialog`'s body).
    The play button and the two-line title go in the `title` slot, "add to playlist" in
    `header-extra`. The Sonic / DJ toggle is a `WlSegmented` (was a raw dense `q-btn-toggle`
    with labels of their own width): `--control-h` tall, equal segments. Filters wrap with `gap` instead of
    `q-gutter-*`; the inline widths (BPM select, BPM / key columns, empty-state text, play column)
    are scoped CSS with a comment each.
  - Differences in the shots: 820 → 800 px wide; the controls bar loses its light background and
    sits in the body, under the same 16 px padding as the list; result rows are inset 8 px instead
    of 16, to line up with the controls; the footer has `WlDialog`'s padding.
  - Not shown in the shots: a list with results (the test library has no analyzed tracks). The
    row markup is unchanged apart from classes.
  - `layout-baseline.json`: 54 → 50 exemptions.
- 2026-12-05 — **Batch 5.3 done** (`Settings`, `TagEditorDialog`, `PlatformsRepo`,
  `StreamPlatform`, plus `AddAlbumArt`, which the tag editor opened in a raw `q-dialog`).
  `ManualTag` stays: nothing opens it (Phase 0), so deleting or rewiring it is the user's call.
  - **Sizes that differ from the inventory**: `Settings` → `lg`, not `md`: its card really rendered
    at 600 px (its `min-width` beat Quasar's 560 px cap), so `md` (480) would have narrowed it;
    `TagEditorDialog` → `xl`, not `md`: it was 820 px wide with a three-column tag row.
  - `Settings`: the title moved to `WlDialog`'s header (was a centred, uppercase caption above the
    tabs); the content keeps one height across tabs (`min-height: 70vh`, was a fixed 78vh card).
    Its eleven inline pixel margins became `st-sep` (the section lines: 24 above, 32 below, all
    four had slightly different values) and `st-mb-section` (32), or Quasar spacing classes
    (20 → 16, 22 → 24); a `-4px` nudge and an empty spacer div are gone.
  - `TagEditorDialog`: header (pencil, file name, "unsaved" badge, its own close that asks before
    dropping changes) in the `title` / `header-extra` slots; footer in `actions`. Cmd/Ctrl+S
    still works: `WlDialog` passes `@keydown` to `q-dialog`, which puts it on its root element
    (checked by hand in a throwaway Playwright test: edit, Cmd+S, the "written" notice shows).
    The cover preview is a `WlDialog 2xl` and `AddAlbumArt` is now a `WlDialog sm` with
    `v-model` (it resets on hide, as the unmounted `q-dialog` content used to; Cancel / Add moved
    to the footer, right-aligned, instead of a red and a blue button spread apart).
  - `PlatformsRepo` (`lg`, a plugin dialog: `<WlDialog ref='dialogRef'>`): the 480 px scroll box is
    gone, the body scrolls; "show incompatible" sits in the footer; the install dialog is a
    `WlDialog sm`.
  - `StreamPlatform`: the connection settings (`xl`, with a title now) and the matches of a track
    (`xl`, track cover and names in the `title` slot). The file is a screen too, so its gutters
    and inline pixels went: the new global `wl-gap-xs|sm|md` replace `q-gutter-xs|sm|md`
    (01-target §3), and five widths moved to commented CSS.
  - Before/after shots of the four (scratch folder). Other differences: `WlDialog`'s 16 px body
    padding instead of 24 + 16 in `Settings`, and the default title style everywhere.
  - Baselines `dialog-settings` and `dialog-tag-editor` updated on purpose.
  - `layout-baseline.json`: 50 → 41 exemptions. `TagEditorDialog` stays under 600 lines (596).
- 2026-12-05 — **Batch 5.4 done** (`ExitDialog`, `ImagePickerDialog`, `SpectrogramDialog`,
  `Keybind`, `HelpButton`, `DevTools`; plus `ToolInputExplorer`, shared with the library folder
  picker).
  - Exit (`sm`, plugin) and DevTools (`2xl`, plugin) use `<WlDialog ref='dialogRef'>`. Exit's
    title is a computed (unsaved / transfers / tagging); its buttons moved to the footer.
    DevTools' action buttons are a wrapping row with `wl-gap-sm`; the log's
    `max-height: calc(100vh - 480px)` moved to commented CSS.
  - Image picker → `2xl` (was 980 px). **The overflow Phase 0 found** (in this dialog and the
    library folder picker) was the explorer's breadcrumb, a sideways scroller with a hidden
    scrollbar that started at the left, so a long path hid the current folder. It is now cut on
    the left: the end of the path stays in view, a short path stays left-aligned (auto margin on
    the last crumb + `justify-content: flex-end`). The probe now reports nothing for either
    dialog.
  - Spectrogram → `xl` (was min 780); its Linear / Logarithmic `q-btn-toggle` is a dense
    `WlSegmented` in `header-extra`; the file path is a `WlPathText` (keeps the file name).
  - Keybind → `sm` (was the content width, about 200 px). Key presses still reach it: `@keydown`
    goes to `q-dialog`'s root (checked with a throwaway Playwright test: a key enables Save). Its
    global `.preview` rule became a scoped `.keybind-preview`.
  - Help → `2xl` with no header (the help pages draw their own title and page badge): was
    `min-width: 1000px` above 1200 px windows and 80% below. The help tab's `-10px` inline margin
    moved to `HelpButton.css`.
  - Before/after shots of the six plus the library folder picker (scratch folder). Other
    differences: titles in `WlDialog`'s style (Exit was `text-h6`, DevTools a centred caption).
    Baseline `dialog-exit` updated on purpose.
  - `layout-baseline.json`: 41 → 29 exemptions.
- 2026-12-05 — **Batch 5.5 done**. Every dialog that lived inside a screen is now its own
  component on `WlDialog`:
  - `App.vue` → `components/app/AppMinSizeDialog.vue` (`sm`, persistent),
    `components/app/AppUpdateDialog.vue` (`md`; changelog box keeps its 220 px scroll, in CSS;
    "Update now" is the right-most button, as in every other footer, instead of two centred
    buttons) and `components/FolderBrowserDialog.vue` (`md`, the non-native folder picker;
    `FolderBrowser` lost its card, title and its 500 × 590 px box; the tree keeps its 400 px
    scroll height).
  - `views/Library.vue` → `components/library/LibraryFolderDialog.vue` (`lg`, was 660): it owns
    the picked path, resets it on show and emits `pick`.
  - `views/Autotagger.vue` and `views/AudioFeatures.vue` (unreachable) → `CliDialog` is now a
    `WlDialog lg` with `v-model` (was a `q-card` of min 700 × 420 inside each view's
    `q-dialog`); its `text-h3` title is the standard title.
  - `views/QuickTag.vue` → `components/quicktag/QtViewDialogs.vue` (unsaved changes `sm`, note
    `sm`, failed files `lg`), reading the screen's state with `useQuickTagView()`. The note
    input still gets focus on show; the save button is still focused by `useQtLifecycle`.
  - **The four screens leave the dialog checks**: they no longer contain a dialog, so the
    gutter and inline-pixel rules (which look only at files with a dialog) stop applying to
    them; their own gutters and pixel styles are screen layout, **Phase 6's** inventory.
  - Before/after shots: min size, update, library folder, CLI, note (scratch folder). The failed
    files dialog has no recipe (it needs a failed save): the markup moved unchanged except
    `q-my-sm` → the body gap and the path wrapping anywhere (`word-break: break-all`).
  - `layout-baseline.json`: 29 → 16 exemptions. Left: `ManualTag` (q-dialog, inline px;
    unreachable, waits for the user) and the screens' `q-btn-toggle` / `spread` (batch 5.6).
- 2026-12-06 — **Batch 5.6, all but the unreachable files.** The 14 raw `q-btn-toggle` of the
  screens (Tag file browser, Discovery mode and match presets, Playlists similarity mode, Quick Tag
  filter builder, Analyzer, Converter, Loudness, Repair) are `WlSegmented`; `spread` is gone.
  - `WlSegmented` gained `inline` (as wide as its labels, each segment its own width) for toolbars
    and the centred tool forms, where full width would stretch the control across an 800 px
    column, and `toggleColor` (Converter's red / amber "delete / trash originals", Loudness'
    amber "change the audio", the purple similarity mode). CLAUDE.md's toggle rule and 01-target
    say when `inline` is allowed. Tested in `ui.spec.ts`.
  - Discovery's four modes in a 270 px sidebar: equal segments cut "Seed & Grow" and "Set
    Journey", so that toggle's segments grow from their label widths (`Discovery.css`, comment).
  - Before/after toggle shots (scratch folder, taken from the old and the new build with the same
    throwaway test): Loudness ×3, Analyzer, Discovery ×2, Tag. Differences: 32 px tall with the
    system's border and `--fs-sm` labels instead of Quasar's 36 px flat buttons with 14 px labels;
    unselected segments on `grey-9`. Not shot: the Playlists similarity toggle (inside a menu),
    the filter builder's two (shown with two or more groups / rules), the Analyzer / Repair
    results filters (shown after a run with errors) and Converter's originals toggle (hidden by
    default): their markup changed the same way. Baseline `discovery` updated on purpose; the
    other screen baselines still pass (the toggles are below the fold, or under the 1% tolerance).
  - `layout-baseline.json`: 16 → 2 exemptions, both `ManualTag` (`q-dialog`, inline px).
  - **Left for the user**: `ManualTag.vue` (nothing sets `manualTagPath`) and
    `views/AudioFeatures.vue` (neither routed nor imported) are unreachable since before this
    refactor. Delete them, or wire them back and migrate them? Until then their recipes stay
    `open: null` and the phase cannot close.
- 2026-12-06 — **Phase 5 done locally** (CI on the 3 systems still to run: nothing is pushed).
  The user decided to **delete** the two unreachable files: `components/ManualTag.vue` and
  `views/AudioFeatures.vue`, with the frontend wiring only they used (`stores/manualtag.ts`,
  `scripts/manualtag.ts`, the `$1t.manualTag` store, `manualTagPath` / `onManualTagDone` in the
  Tag screen's context, the `audiofeatures` drop context in `stores/os.ts`, the 21 `mt.*` texts
  in both languages, and their two recipes). "Search tag" and the tools menu keep opening the
  Auto Tag tool (`onManualTag`), as they already did. The backend's `manualTag` actions and the
  `audioFeatures` settings stay: the Spotify keys stored there are still used by `SpotifyLogin`.
  - `layout-baseline.json`: 2 → **0 exemptions**.
  - Every recipe of `e2e/dialogs.ts` can be opened, so the `migrated` flag, `open: null` and
    `reason` are gone (that was task 7.2's) and `e2e/layout.spec.ts` fails on any finding in any
    dialog at both sizes.
