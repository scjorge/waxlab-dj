# Phase 5: Migrate every dialog

**Status:** ⬜ · **Size:** L · **Depends on:** Phase 4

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

- [ ] **5.1 Quick Tag tool dialogs** (7, alike): `QtAnalyzerDialog`, `QtAutoTagDialog`,
      `QtBatchConvertDialog`, `QtConvertDialog`, `QtLoudnessDialog`, `QtRenameDialog`,
      `QtRepairDialog`. Expect a shared "tool dialog" shape; if all seven repeat it, one
      `QtToolDialog` wrapper over `WlDialog` (CLAUDE.md, "No repetition").
- [ ] **5.2 Playlists and Discovery**: `PlaylistNodeDialog`, `SmartRulesDialog`,
      `DiscoveryPlaylistTreeDialog`, `DiscoveryTrackPickerDialog`, `SimilarTracksDialog`
      (the last one is big: one commit of its own).
- [ ] **5.3 Settings and editors**: `Settings`, `TagEditorDialog`, `ManualTag`, `PlatformsRepo`,
      `StreamPlatform`. These are large forms: migrate section by section; `Settings` and
      `TagEditorDialog` are near the 600-line limit, so the migration should shrink them (run
      `node scripts/check-size.mjs --update` after).
- [ ] **5.4 Small dialogs**: `ExitDialog`, `ImagePickerDialog`, `SpectrogramDialog`, `Keybind`,
      `HelpButton`, `DevTools`.
- [ ] **5.5 Dialogs inside views and App**: the dialogs of `App.vue`, `views/Library.vue`,
      `views/Autotagger.vue`, `views/AudioFeatures.vue`, `views/QuickTag.vue`. Only the dialogs;
      the page layout of these views is Phase 6. Where a dialog is inline in a view, extract it to
      its own component first (also helps the size limits).
- [ ] **5.6 Close the phase**: the `q-dialog` and `q-btn-toggle` entries of the baseline are empty;
      every registry entry is `migrated: true`; the layout spec fails on any dialog.

## Done criteria

- [ ] Every row of the inventory is ✅.
- [ ] The baseline has no file for the dialog rules (raw `q-dialog`, `q-btn-toggle`, gutters in
      dialogs, `spread`).
- [ ] The layout spec runs enforced over every dialog at both sizes.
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
