# Phase 2: Layout components (`components/ui/`)

**Status:** ⬜ · **Size:** M · **Depends on:** Phase 1

## Goal

Build the components of [01-target.md §2](../01-target.md#2-components-clientsrccomponentsui), so
that laying out a dialog correctly is the easy path. No existing screen uses them yet (that is
Phase 3 onwards), so nothing visible changes.

## Scope

- `client/src/components/ui/` (new folder): `WlDialog.vue`, `WlFormGrid.vue`, `WlSegmented.vue`,
  `WlSection.vue`, `WlPathText.vue`, `WlSlider.vue`, and an `index.ts` re-exporting them.
- Specs next to them (`*.spec.ts`), with the test setup vitest already has for `.vue` files; if
  none exists, add `@vue/test-utils` as a dev dependency (ask the user first, it is a new
  dependency) or test the pure parts in `logic/`.
- A gallery: a dev-only route or a Playwright fixture page that renders each component in its
  states, for screenshots and the layout probe.

## Tasks

- [ ] **2.1 `WlDialog`**: API of 01-target. Body that never scrolls sideways (`overflow-x: hidden`,
      `> * { min-width: 0 }`), width `min(var(--dialog-<size>), 92vw)`, `max-height:
      var(--dialog-max-h)`, header with title and close (hidden while `persistent`), `actions`
      slot. Keyboard: Escape closes unless persistent (Quasar's default), focus on open as today.
- [ ] **2.2 `WlFormGrid`** with `cols` 1–3, `align`, the global `.wl-span-all`, and the collapse to
      one column under 520 px (container query or a width class set by `WlDialog`).
- [ ] **2.3 `WlSegmented`**: wraps `q-btn-toggle`; `--control-h` (or `--control-h-sm` when
      `dense`); equal segments; one-line labels with an ellipsis; disabled options. It replaces
      `components/edit/exportToggle.css` in Phase 3.
- [ ] **2.4 `WlSection`, `WlPathText`, `WlSlider`** as described in 01-target.
- [ ] **2.5 Specs**: each component's props and slots, and the CSS contract that prevents the bug
      (the body has `overflow-x: hidden`; the grid uses `gap`, not margins; segments have the
      height token). Pure helpers (for example `WlPathText`'s shortening) in `logic/` with a spec.
- [ ] **2.6 Gallery and layout check**: the gallery shows every component with long labels, long
      paths and many options; the Phase 0 probe runs on it and must report nothing at 1400×900 and
      1024×700. Add the gallery to the visual baselines.
- [ ] **2.7 Document**: a short header comment in each component (what it is for, the API), and
      the final API in [01-target.md](../01-target.md) if it changed.

## Done criteria

- [ ] The six components exist, with specs, documented.
- [ ] The gallery passes the layout probe at both sizes and has a visual baseline.
- [ ] No existing screen changed: visual baselines green; vue-tsc, ESLint, vitest, Playwright,
      size and duplication guards green.

## How to verify

README, "Verifying a change", plus a screenshot of the gallery in the execution notes.

## Risks and rollback

- Over-design: build only what 01-target lists; a new component needs two real users (CLAUDE.md,
  "No repetition").
- Quasar's own sizes fight the tokens (field heights, button padding): solve it once, in the
  component's scoped CSS with `:deep`, never per screen.
- New files only: rollback is reverting the commits.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
