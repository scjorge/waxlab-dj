# Phase 4: Guards in the build

**Status:** 🔄 · **Size:** M · **Depends on:** Phase 3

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

- [x] **4.1 ESLint rules** (in a block with `files: ['src/**/*.vue']`, `ignores` from the
      baseline):
      - `vue/no-restricted-html-elements`: `q-dialog` and `q-btn-toggle` outside
        `src/components/ui/**`, with a message pointing to `WlDialog` / `WlSegmented`;
      - `vue/no-restricted-class`: `/^q-col-gutter/` and `/^q-gutter/` in dialog files (the files of
        the inventory and any `*Dialog.vue`);
      - `vue/no-restricted-static-attribute`: `spread` on `q-btn-toggle`;
      - `vue/no-restricted-syntax` (or `no-restricted-static-attribute` with a value pattern):
        static `style` attributes with a `px` value for width, height, margin, padding or gap.
      Each rule gets its own message naming the component or token to use instead.
- [x] **4.2 Baseline**: `client/layout-baseline.json` maps each rule to the files that break it
      today (generate it by running ESLint with the rules on and collecting the files). The config
      reads it, so those files are ignored for that rule only.
- [x] **4.3 Baseline guard**: `scripts/check-layout-baseline.mjs` fails when the baseline has a
      file that is not in `develop`'s baseline (it only shrinks) and, with `--update`, removes the
      files that no longer break their rule. Wire it into the `Architecture guards` CI job next to
      `check-size.mjs`.
- [x] **4.4 Layout spec enforced**: `e2e/layout.spec.ts` fails for violations in dialogs whose
      inventory status is ✅ (the registry entry gets `migrated: true`), and keeps reporting the
      rest. The Edit export dialog is the first one enforced.
- [x] **4.5 Prove the guards**: on a throwaway branch, reintroduce the `0e953ca` markup in a new
      dialog file and show that ESLint and the layout spec both fail (output in the notes); then
      drop the branch.
- [x] **4.6 Docs**: the "What the build blocks" section of CLAUDE.md lists the layout rules and the
      baseline (one or two lines, same style as the size and duplication guards).

## Done criteria

- [x] ESLint fails on new layout debt in any file not in the baseline; CI runs it (it already runs
      `eslint --max-warnings 0`).
- [x] The baseline guard runs in CI and refuses a growing baseline.
- [x] The layout spec fails for migrated dialogs; the proof of 4.5 is in the notes.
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
- 2026-12-05 — **Tasks 4.1–4.6 done; the phase waits for CI** (one commit). Nothing has been
  pushed: "CI green on the 3 systems" is checked once the user pushes.
  - **4.1** The rules live in `client/layout-rules.js`, spread into `eslint.config.js`. Five
    checks, each with its own message naming the component or token to use:
    `q-dialog` and `q-btn-toggle` outside `components/ui/` (`vue/no-restricted-html-elements`),
    `gutter-in-dialog` (`vue/no-restricted-syntax` on a static `class` with `q-gutter-*` /
    `q-col-gutter-*`: `no-restricted-class` can't carry a message), `toggle-spread` and `inline-px`
    (`vue/no-restricted-static-attribute`, the latter on a static `style` with a px width, height,
    margin, padding or gap). "Files with a dialog" are the `*Dialog.vue` files and any file whose
    source has `<q-dialog` or `<WlDialog`, read when the config loads, so a new dialog anywhere
    gets the rules.
    Two checks share `no-restricted-static-attribute`, and ESLint replaces a rule's options
    instead of merging them, so the exemptions can't be `ignores`: the config has one block per
    `.vue` file with the options of every check that applies to it.
  - **4.2** `client/layout-baseline.json`, generated with the rules on and no exemptions: q-dialog
    28 files, q-btn-toggle 12, gutter-in-dialog 17, toggle-spread 4, inline-px 26 (87 in all; the
    migrated export dialog is in none).
  - **4.3** `scripts/check-layout-baseline.mjs`: lints with `WL_LAYOUT_BASELINE=none` (the ESLint
    Node API from the client's dependencies), fails on an entry whose file no longer breaks its
    check (`--update` removes those, never adds), and on an entry the base branch doesn't have
    (`--base <ref>`, default `$LAYOUT_BASE` or `origin/develop`; skipped with a note when the base
    has no baseline). CI: the `Architecture guards` job now checks out the full history, installs
    the client and runs it against `origin/<base>` on pull requests and the previous head on
    pushes.
  - **4.4** `e2e/layout.spec.ts` fails for registry entries with `migrated: true` (the export
    dialog and the three gallery sizes) and still reports the rest.
  - **4.5** Proof, with the three files of `0e953ca` put back in the tree and restored afterwards:
    - ESLint: 11 errors (the raw `q-dialog`, 4 raw `q-btn-toggle`, 4 `spread`, 2 gutters).
    - Layout spec: `edit-export` fails at 1400×900 and 1024×700 (`overflow-x` on the body and
      five toggle segments 56 px tall).
    - Baseline guard: an entry for a file that no longer breaks its check fails ("run --update");
      `--update` removes it. Growth: on a throwaway branch `tmp-layout-proof` whose baseline
      lacked `Settings.vue` under q-dialog, `--base tmp-layout-proof` failed with "gained
      exemptions that tmp-layout-proof doesn't have: q-dialog: src/components/Settings.vue"
      (exit 1); against `HEAD` it passes. Branch deleted.
    - **Hole found:** `EditExportOptions.vue` of `0e953ca` had gutters too, but it has no dialog
      of its own, so the file-level rule doesn't look at it. The layout spec catches what it
      causes; Phase 6 widens the gutter rule to every file.
  - **4.6** CLAUDE.md, "What the build blocks" and "Build and tests"; README's verification
    commands run the new guard.
  - Checks: vue-tsc, ESLint, vitest (174), full Playwright (106 passed, 5 skipped), size,
    duplication and layout-baseline guards green locally.
