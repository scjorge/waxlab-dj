# Phase 4: Guards in the build

**Status:** ⬜ · **Size:** M · **Depends on:** Phase 3

## Goal

Make the rules of [01-target.md §3](../01-target.md#3-rules) fail CI, so new code can't bring the
problem back while the old code is migrated. Files not migrated yet are exempt through a baseline
that may only shrink (as `scripts/size-baseline.json` does for file sizes).

## Scope

- `client/eslint.config.js`: the layout rules.
- `client/layout-baseline.json` (new): files exempt from each rule.
- `scripts/check-layout-baseline.mjs` (new) and the `Architecture guards` job of
  `.github/workflows/ci.yml`.
- `client/e2e/layout.spec.ts`: from report-only to failing, for migrated dialogs.

## Tasks

- [ ] **4.1 ESLint rules** (in a block with `files: ['src/**/*.vue']`, `ignores` from the
      baseline):
      - `vue/no-restricted-html-elements`: `q-dialog` and `q-btn-toggle` outside
        `src/components/ui/**`, with a message pointing to `WlDialog` / `WlSegmented`;
      - `vue/no-restricted-class`: `/^q-col-gutter/` and `/^q-gutter/` in dialog files (the files of
        the inventory and any `*Dialog.vue`);
      - `vue/no-restricted-static-attribute`: `spread` on `q-btn-toggle`;
      - `vue/no-restricted-syntax` (or `no-restricted-static-attribute` with a value pattern):
        static `style` attributes with a `px` value for width, height, margin, padding or gap.
      Each rule gets its own message naming the component or token to use instead.
- [ ] **4.2 Baseline**: `client/layout-baseline.json` maps each rule to the files that break it
      today (generate it by running ESLint with the rules on and collecting the files). The config
      reads it, so those files are ignored for that rule only.
- [ ] **4.3 Baseline guard**: `scripts/check-layout-baseline.mjs` fails when the baseline has a
      file that is not in `develop`'s baseline (it only shrinks) and, with `--update`, removes the
      files that no longer break their rule. Wire it into the `Architecture guards` CI job next to
      `check-size.mjs`.
- [ ] **4.4 Layout spec enforced**: `e2e/layout.spec.ts` fails for violations in dialogs whose
      inventory status is ✅ (the registry entry gets `migrated: true`), and keeps reporting the
      rest. The Edit export dialog is the first one enforced.
- [ ] **4.5 Prove the guards**: on a throwaway branch, reintroduce the `0e953ca` markup in a new
      dialog file and show that ESLint and the layout spec both fail (output in the notes); then
      drop the branch.
- [ ] **4.6 Docs**: the "What the build blocks" section of CLAUDE.md lists the layout rules and the
      baseline (one or two lines, same style as the size and duplication guards).

## Done criteria

- [ ] ESLint fails on new layout debt in any file not in the baseline; CI runs it (it already runs
      `eslint --max-warnings 0`).
- [ ] The baseline guard runs in CI and refuses a growing baseline.
- [ ] The layout spec fails for migrated dialogs; the proof of 4.5 is in the notes.
- [ ] All checks green on CI on the 3 systems.

## How to verify

README, "Verifying a change", plus `node scripts/check-layout-baseline.mjs`.

## Risks and rollback

- `vue/no-restricted-class` only sees static classes: a gutter class built in `:class` escapes it.
  The layout spec is the safety net for those; note any such file in the baseline review.
- A rule too broad blocks unrelated work: start with dialogs only (rules 1–3), widen to screens in
  Phase 6.
- Rollback: revert the commit; the baseline file is the only state.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
