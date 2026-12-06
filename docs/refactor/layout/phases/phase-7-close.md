# Phase 7: Close, empty baselines, measure again

**Status:** ⬜ · **Size:** S · **Depends on:** Phase 6

## Goal

Prove the refactor reached its target, remove the scaffolding that only the migration needed, and
leave the rules where every session reads them (CLAUDE.md), as the 2026 architecture refactor did.

## Tasks

- [ ] **7.1 Measure again** with the commands of [00-diagnosis.md](../00-diagnosis.md) and write a
      before/after table in the notes: dialogs on `WlDialog`, distinct dialog widths, gutter uses
      inside scrolling areas, static inline styles, dialogs with a visual baseline and under the
      layout spec.
- [ ] **7.2 Remove the scaffolding**: `client/layout-baseline.json` empty → delete it and the
      baseline reading in `eslint.config.js`; `scripts/check-layout-baseline.mjs` and its CI step
      go too (the lint rules alone keep the code clean). The `migrated` flag in `e2e/dialogs.ts`
      goes (every dialog is enforced): **done early, in 5.6**.
- [ ] **7.3 Rules in CLAUDE.md are the living spec**: the "Layout" section and "What the build
      blocks" match what the code enforces; ADR 001 gets a "Done" note with the commit.
- [ ] **7.4 Archive the plan**: mark every phase ✅ in the README, then delete
      `docs/refactor/layout/` in a final commit whose message points to the previous commit (the
      plan stays in git history, as `docs/refactor/` did up to `fea736e`). Mention it in
      `docs/decisions/README.md`.

## Done criteria

- [ ] The before/after table is recorded (in the commit message of 7.4 and in ADR 001).
- [ ] No baseline, no exemption: every `.vue` file follows the layout rules; every dialog passes the
      layout spec.
- [ ] CI green on the 3 systems.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
