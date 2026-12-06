# Phase 6: Screens, panels and inline styles

**Status:** ⬜ · **Size:** L · **Depends on:** Phase 5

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

- [ ] **6.1 Measure and sort**: list the inline styles per file (command in
      [00-diagnosis.md](../00-diagnosis.md)), classify each as *static* (a fixed number: must go)
      or *dynamic* (bound to data, like `:style='{ width: sidebarWidth + "px" }'`: may stay).
      Record the counts per file in the notes; that list drives 6.2–6.4.
- [ ] **6.2 Tool screens** (`Converter`, `Loudness`, `Analyzer`, `Renamer`, `Autotagger`,
      `AudioFeatures`) and their shared `components/tools/`: page width and section spacing from
      tokens; forms on `WlFormGrid`; toggles on `WlSegmented`.
- [ ] **6.3 Library, Playlists, Discovery, Stream**: toolbars and side panels; `q-gutter-*` only
      where nothing scrolls; static inline styles out.
- [ ] **6.4 Edit and the player**: `components/edit/*` panels (inspector, toolbar, side explorer)
      and the player deck, keeping the dense look (`--control-h-sm`, `--fs-2xs`/`--fs-xs`).
- [ ] **6.5 Widen the rules**: the gutter and inline-style rules of Phase 4 apply to every `.vue`
      file (gutters: only inside scrolling containers if a rule can tell, else everywhere with
      `q-gutter-*` allowed in a short, explicit list of toolbar files). Regenerate the baseline for
      the new scope; it must shrink to empty by the end of the phase.
- [ ] **6.6 Screenshots and verification** per screen, as in Phase 5: before/after, differences
      explained, visual baselines updated on purpose.

## Done criteria

- [ ] No static inline `style` with a size or spacing in `.vue` files (dynamic bindings allowed).
- [ ] The layout rules apply to every component; the baseline is empty.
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
