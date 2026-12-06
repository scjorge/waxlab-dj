# Phase 3: Reference migration, the Edit export dialog

**Status:** ✅ · **Size:** S · **Depends on:** Phase 2

## Goal

Move one real dialog onto the components and make it the example every later migration copies.
The Edit export dialog is the natural pick: it caused this refactor, it is recent, and it uses
almost every component (grid, segmented toggles, sections, sliders, a path, a progress bar).

## Scope

- `client/src/components/edit/EditExportDialog.vue`, `EditExportOptions.vue`.
- Delete `client/src/components/edit/exportToggle.css`.
- No change to the behavior or to the Rust side.

## Tasks

- [x] **3.1 Before screenshots** of the dialog (WAV defaults; MP3 + VBR + loudness; FLAC + tags
      open; exporting with progress) with `shotDialog` (Phase 0), saved outside the repo; list
      them in the notes.
- [x] **3.2 Migrate**: `WlDialog size='md'` (today 460 fixed → 480: a deliberate change, note
      it), `WlFormGrid` for the field pairs, `WlSegmented` for stereo/mono, normalize, range and
      targets, `WlSection` for Normalize / Tags / Render, `WlSlider` for the 0–N settings,
      `WlPathText` for the destination (replaces the hand-made `shortDestination`). Remove the
      scoped CSS that the components now cover.
- [x] **3.3 After screenshots** of the same states; compare. The only differences allowed are the
      ones written in the notes (width 460 → 480, anything else the user accepts). Update the
      visual baseline of the dialog on purpose (`--update-snapshots`) and say so.
- [x] **3.4 Verify**: `e2e/edit-export.spec.ts` green, the layout probe reports nothing for this
      dialog, the full verification of the README. Mark the dialog ✅ in the inventory.

## Done criteria

- [x] The dialog uses only `components/ui/` for its layout; `exportToggle.css` is gone.
- [x] Before/after screenshots in the notes, differences explained.
- [x] e2e, layout probe and all checks green.

## How to verify

README, "Verifying a change"; `npx playwright test e2e/edit-export.spec.ts e2e/visual.spec.ts e2e/layout.spec.ts`.

## Risks and rollback

- The dialog is used by a real flow (mixdown export): `e2e/edit-export.spec.ts` covers it; it
  selects controls by label and `data-test`, keep those working (move the `data-test` attributes
  to the new components or pass them through).
- One commit; rollback is reverting it.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
- 2026-12-05 — **Phase done** (tasks 3.1–3.4, one commit).
  - **3.1** Before shots (throwaway spec, deleted; files kept outside the repo in the session's
    scratch folder): `1-wav`, `2-mp3-vbr-loudness`, `3-flac-tags`, `4-exporting`. The exporting
    state is caught by holding back `editMixdownDone` with `fakeServer` (a 3 s mixdown otherwise
    ends before the shot) and releasing it afterwards.
  - **3.2** `EditExportDialog` is a `WlDialog size='md'` with the render choices in a `WlSection`
    of two `WlSegmented` and the destination in a `WlPathText` (the hand-made `shortDestination`
    is gone, `tailPath` does the same). `EditExportOptions` uses `WlFormGrid` for the field pairs,
    `WlSlider`, `WlSegmented` for stereo/mono and normalize, and `WlSection` for Normalize and
    the collapsible Tags. `exportToggle.css`, the `exp-grid`/`exp-slider` CSS and the dialog's
    scoped import of `views/Edit.css` (nothing in it styled the dialog) are gone.
  - **3.3** After shots of the same four states. Differences, all on purpose:
    - width 460 → 480 (`--dialog-md`);
    - the option rows are 8 px apart (`--form-gap`) instead of 10 (off the scale);
    - the body grows up to 80vh (`--dialog-max-h`) before it scrolls, instead of 70vh: with
      FLAC and the tags open it no longer scrolls at 1400×900;
    - while exporting, the close button is hidden (`WlDialog` hides it while persistent) instead
      of greyed out;
    - `WlDialog`'s footer gets 8 px on top, as the old `q-card-actions` had (the gallery baseline
      moved with it).
    Baselines `dialog-edit-export` and `dialog-ui-gallery-md` updated with `--update-snapshots`.
  - **3.4** `e2e/edit-export.spec.ts` green (it selects by label and `data-test`, which
    `WlSegmented` passes through); the probe reports nothing at both sizes; the registry entry is
    `migrated: true`; inventory row ✅. Full Playwright (106 passed, 5 skipped), vitest (174),
    vue-tsc, ESLint, size and duplication guards green.
