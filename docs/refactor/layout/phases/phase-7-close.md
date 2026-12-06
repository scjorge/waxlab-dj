# Phase 7: Close, empty baselines, measure again

**Status:** ✅ · **Size:** S · **Depends on:** Phase 6

## Goal

Prove the refactor reached its target, remove the scaffolding that only the migration needed, and
leave the rules where every session reads them (CLAUDE.md), as the 2026 architecture refactor did.

## Tasks

- [x] **7.1 Measure again** with the commands of [00-diagnosis.md](../00-diagnosis.md) and write a
      before/after table in the notes: dialogs on `WlDialog`, distinct dialog widths, gutter uses
      inside scrolling areas, static inline styles, dialogs with a visual baseline and under the
      layout spec.
- [x] **7.2 Remove the scaffolding**: `client/layout-baseline.json` empty → delete it and the
      baseline reading in `eslint.config.js`; `scripts/check-layout-baseline.mjs` and its CI step
      go too (the lint rules alone keep the code clean). The `migrated` flag in `e2e/dialogs.ts`
      goes (every dialog is enforced): **done early, in 5.6**.
- [x] **7.3 Rules in CLAUDE.md are the living spec**: the "Layout" section and "What the build
      blocks" match what the code enforces; ADR 001 gets a "Done" note with the commit.
- [x] **7.4 Archive the plan**: mark every phase ✅ in the README, then delete
      `docs/refactor/layout/` in a final commit whose message points to the previous commit (the
      plan stays in git history, as `docs/refactor/` did up to `fea736e`). Mention it in
      `docs/decisions/README.md`.

## Done criteria

- [x] The before/after table is recorded (in the commit message of 7.4 and in ADR 001).
- [x] No baseline, no exemption: every `.vue` file follows the layout rules; every dialog passes the
      layout spec.
- [x] CI green on the 3 systems.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
- 2026-12-06 — **7.1–7.3 done.** 7.1: the before/after table is in ADR 001 ("Done"): raw
  `q-dialog` 29 → 1 (`WlDialog`), dialog widths 9 → the 5 tokens, gutters 127 → 0, inline pixel
  sizes 179 → 0, constant `:style` 20 → 0, dialogs under the layout probe 0 → 29, with a visual
  baseline 0 → 8. 7.2: `client/layout-baseline.json`, `scripts/check-layout-baseline.mjs` and its
  CI step are deleted; `layout-rules.js` has no exemption reading (the `Architecture guards` job no
  longer needs the git history or pnpm). 7.3: CLAUDE.md ("Layout", "What the build blocks",
  "Build and tests") matches what the code enforces; the code comments that pointed to this plan
  point to ADR 001 or CLAUDE.md, so deleting the plan (7.4) leaves no dead reference.
- 2026-12-06 — **7.4 done.** CI green on the 3 systems at `3b45f6a` (the last red was a Windows-only
  leftover temporary on a cancelled transcode, fixed in `waxlab-media/src/tree.rs`). Every phase is
  ✅; the next commit deletes `docs/refactor/layout/`, with the before/after table in its message.
