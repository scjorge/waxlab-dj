# Phase 3: Reference migration, the Edit export dialog

**Status:** ⬜ · **Size:** S · **Depends on:** Phase 2

## Goal

Move one real dialog onto the components and make it the example every later migration copies.
The Edit export dialog is the natural pick: it caused this refactor, it is recent, and it uses
almost every component (grid, segmented toggles, sections, sliders, a path, a progress bar).

## Scope

- `client/src/components/edit/EditExportDialog.vue`, `EditExportOptions.vue`.
- Delete `client/src/components/edit/exportToggle.css`.
- No change to the behavior or to the Rust side.

## Tasks

- [ ] **3.1 Before screenshots** of the dialog (WAV defaults; MP3 + VBR + loudness; FLAC + tags
      open; exporting with progress) with `shotDialog` (Phase 0), saved outside the repo; list
      them in the notes.
- [ ] **3.2 Migrate**: `WlDialog size='md'` (today 460 fixed → 480: a deliberate change, note
      it), `WlFormGrid` for the field pairs, `WlSegmented` for stereo/mono, normalize, range and
      targets, `WlSection` for Normalize / Tags / Render, `WlSlider` for the 0–N settings,
      `WlPathText` for the destination (replaces the hand-made `shortDestination`). Remove the
      scoped CSS that the components now cover.
- [ ] **3.3 After screenshots** of the same states; compare. The only differences allowed are the
      ones written in the notes (width 460 → 480, anything else the user accepts). Update the
      visual baseline of the dialog on purpose (`--update-snapshots`) and say so.
- [ ] **3.4 Verify**: `e2e/edit-export.spec.ts` green, the layout probe reports nothing for this
      dialog, the full verification of the README. Mark the dialog ✅ in the inventory.

## Done criteria

- [ ] The dialog uses only `components/ui/` for its layout; `exportToggle.css` is gone.
- [ ] Before/after screenshots in the notes, differences explained.
- [ ] e2e, layout probe and all checks green.

## How to verify

README, "Verifying a change"; `npx playwright test e2e/edit-export.spec.ts e2e/visual.spec.ts e2e/layout.spec.ts`.

## Risks and rollback

- The dialog is used by a real flow (mixdown export): `e2e/edit-export.spec.ts` covers it; it
  selects controls by label and `data-test`, keep those working (move the `data-test` attributes
  to the new components or pass them through).
- One commit; rollback is reverting it.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
