# Phase 2: Layout components (`components/ui/`)

**Status:** ✅ · **Size:** M · **Depends on:** Phase 1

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

- [x] **2.1 `WlDialog`**: API of 01-target. Body that never scrolls sideways (`overflow-x: hidden`,
      `> * { min-width: 0 }`), width `min(var(--dialog-<size>), 92vw)`, `max-height:
      var(--dialog-max-h)`, header with title and close (hidden while `persistent`), `actions`
      slot. Keyboard: Escape closes unless persistent (Quasar's default), focus on open as today.
- [x] **2.2 `WlFormGrid`** with `cols` 1–3, `align`, the global `.wl-span-all`, and the collapse to
      one column under 520 px (container query or a width class set by `WlDialog`).
- [x] **2.3 `WlSegmented`**: wraps `q-btn-toggle`; `--control-h` (or `--control-h-sm` when
      `dense`); equal segments; one-line labels with an ellipsis; disabled options. It replaces
      `components/edit/exportToggle.css` in Phase 3.
- [x] **2.4 `WlSection`, `WlPathText`, `WlSlider`** as described in 01-target.
- [x] **2.5 Specs**: each component's props and slots, and the CSS contract that prevents the bug
      (the body has `overflow-x: hidden`; the grid uses `gap`, not margins; segments have the
      height token). Pure helpers (for example `WlPathText`'s shortening) in `logic/` with a spec.
- [x] **2.6 Gallery and layout check**: the gallery shows every component with long labels, long
      paths and many options; the Phase 0 probe runs on it and must report nothing at 1400×900 and
      1024×700. Add the gallery to the visual baselines.
- [x] **2.7 Document**: a short header comment in each component (what it is for, the API), and
      the final API in [01-target.md](../01-target.md) if it changed.

## Done criteria

- [x] The six components exist, with specs, documented.
- [x] The gallery passes the layout probe at both sizes and has a visual baseline.
- [x] No existing screen changed: visual baselines green; vue-tsc, ESLint, vitest, Playwright,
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
- 2026-12-05 — **Phase done** (tasks 2.1–2.7, one commit).
  - **2.1–2.4** `client/src/components/ui/`: `WlDialog`, `WlFormGrid`, `WlSegmented`, `WlSection`,
    `WlPathText`, `WlSlider` and `index.ts`. Each has a header comment with what it's for and its
    API. `WlSegmented` is the CSS of `components/edit/exportToggle.css` on tokens (same 32 px,
    12 px label, 4 px radius), so Phase 3 can swap it in with no visible change.
  - **Decisions** (01-target updated):
    - *Field height:* dense fields keep Quasar's 40 px; `--control-h` (32) is for toggle segments
      and dense buttons (the question left open by Phase 0). Changing every form's fields to 32 px
      is a visible change of every screen; the user can still ask for it.
    - *Grid collapse:* `auto-fill` with a 120 px minimum column instead of "one column under 520 px
      of dialog": the latter would have collapsed every `md` dialog.
    - *Slider value column* `minmax(22px, auto)` (not `auto`), so the slider doesn't move when the
      value gains a digit.
    - The gallery is a lazy route (`/ui-gallery`, linked from DevTools, F3), not a test fixture:
      it then ships in the release binary the e2e tests run against, and costs nothing at startup.
  - **Found in the gallery:** with the label ellipsis on Quasar's content box (as
    `exportToggle.css` does), a centred label that doesn't fit is cut on both sides
    ("udness (integrated LUF"). `WlSegmented` puts it on the label span. The export dialog has the
    same latent bug; Phase 3 removes it with `exportToggle.css`.
  - **2.5** `ui.spec.ts` (17 tests: props, slots, `show()`/`hide()`, the dense and disabled
    states, and the CSS contract read from each SFC's `<style>`) and `logic/pathText.spec.ts`
    (4). The component specs mount with all of Quasar registered (`components/ui/testing.ts`); for
    that `vitest.config.ts` resolves `quasar` to its browser build (Node picks the server build,
    which can't mount). `@vue/test-utils` and happy-dom were already dev dependencies.
  - **2.6** Gallery recipes `ui-gallery-sm|md|2xl` in `e2e/dialogs.ts` (`migrated: true`): the
    probe reports nothing at 1400×900 and 1024×700. Baseline `dialog-ui-gallery-md` in
    `visual.spec.ts`.
  - **2.7** Header comments; 01-target §2 has the final API (+ "Control heights", "Gallery");
    CLAUDE.md's Layout section and the LAYOUT comment of `tokens.scss` point to the components.
  - Checks: vue-tsc, ESLint, vitest (174), full Playwright (106 passed, 5 skipped), size and
    duplication guards green. No existing screen changed (all baselines pass).
