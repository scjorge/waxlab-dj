# 001 — One layout system for the frontend

**Status:** accepted, implemented · 2026-12-05, done 2026-12-06 (plan: `docs/refactor/layout/` in
git history, up to commit `418819e`)

## Context

The Edit export dialog shipped (commit `0e953ca`) with 1110 px of content in a 534 px body and
56 px tall toggles: Quasar's `q-col-gutter-*` / `q-gutter-*` classes use negative margins, which
inside a body with `overflow-y: auto` become sideways scroll, and `q-btn-toggle … spread` stretched
the segments. It was fixed in `e03f76b`, but nothing in the build could have caught it:

- 29 files have a dialog, sized with 9 different widths, 14 of 16 with `min-width` (they grow with
  their content);
- 127 uses of the gutter classes and 714 inline `style` attributes, all invisible to any check;
- `client/src/style/tokens.scss` describes a design system in comments, but nothing enforces it;
- `visual.spec.ts` screenshots the screens, no dialog; no test measures a layout.

The product rule of CLAUDE.md is that guarantees come from the architecture and the tests, not from
review. The same applies to how screens are laid out.

## Decision

1. **Tokens** in `tokens.scss` for what was missing: control heights (`--control-h` 32 px,
   `--control-h-sm` 24 px), gaps (`--form-gap`, `--section-gap`), five dialog widths
   (`--dialog-sm|md|lg|xl|2xl`: 400 / 480 / 640 / 800 / 960 px) and `--dialog-max-h`. A dialog width is
   always `min(var(--dialog-*), 92vw)`, never `min-width`.
2. **Layout components** in `client/src/components/ui/` (`WlDialog`, `WlFormGrid`, `WlSegmented`,
   `WlSection`, `WlPathText`, `WlSlider`) that make the correct layout the easy path: a dialog body
   that never scrolls sideways, grids with `gap`, compact full-width toggles.
3. **Rules** (CLAUDE.md, "Layout"): dialogs on `WlDialog`, fields on a grid with `gap`, no gutter
   classes inside scrolling areas, no `spread`, no pixel values in inline styles, one density per
   form.
4. **Checks in the build**: ESLint rules (`vue/no-restricted-html-elements`,
   `vue/no-restricted-class`, `vue/no-restricted-static-attribute`) and a Playwright layout test
   that opens every dialog and fails on sideways overflow or oversized controls. Files not migrated
   yet are listed in a baseline that may only shrink, as `scripts/size-baseline.json` does.
5. **Gradual migration** (strangler), dialog batches then screens, each with before/after
   screenshots.

## Consequences

- New dialogs and panels must use the components (once they exist) and the tokens; a layout that
  overflows fails CI instead of reaching users.
- Migrated dialogs may change a little on purpose (widths snapped to the five sizes, spacing to the
  scale); each change is recorded with screenshots and approved by the user when it is more than
  that. Decided with the user (2026-12-05): settings and tag editor (513 px today) snap to `md`,
  platforms repo (570) to `lg`, and the wide viewers (image picker 980, dev tools 900, help) get
  the fifth size, `2xl` (960).
- Quasar's gutter classes stay allowed outside scrolling areas (toolbars, rows) until the screens
  phase; the lint rules start with dialogs and widen later.
- One more set of components to keep: they are small, have specs, and replace per-dialog CSS.

## Done (2026-12-06)

Every phase of the plan is in (dialogs in Phase 5, `5e82e51`; screens and the rules on every file
in Phase 6, `7bcfd4c`). The exemption list and its checker are gone: the lint rules apply to every
component with no exemption, and the layout probe runs on every dialog. Measured with the commands
of the diagnosis, before (`e03f76b`) and after:

| Measure | Before | After |
|---|---|---|
| Files with a raw `<q-dialog>` | 29 | 1 (`WlDialog` itself) |
| Dialogs built on `WlDialog` | 0 | 30, in 25 files |
| Dialog widths | 9 distinct, 14 of 16 with `min-width` | the 5 tokens, `width: min(var(--dialog-*), 92vw)` |
| `q-gutter-*` / `q-col-gutter-*` uses | 127 | 0 (`wl-gap-*`, `wl-stack-*`, `WlFormGrid`) |
| Inline `style` with a pixel size or spacing | 179 (counted in Phase 6) | 0 |
| Constant `:style` strings | 20 | 0 |
| Inline `style` attributes in all | 714 | 453 (colours, flex, overflow, tokens) |
| Files with a `q-card` | 49 | 21 |
| Dialogs opened by the layout probe (`e2e/dialogs.ts`) | 0 | 29 recipes, every dialog |
| Dialogs with a visual baseline | 0 | 8 (plus 11 screens) |

The consequence above on gutters changed in Phase 6: they are not allowed anywhere now. The screens
gained their own tokens (`--page-*`, `--field-*`, `--menu-*`, `--icon-slot`, `--empty-text-w`), with
`wl-*` classes in `style/app.scss`.
