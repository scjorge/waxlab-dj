# Phase 0: Safety net, every dialog opens in a test

**Status:** ⬜ · **Size:** M · **Depends on:** nothing

## Goal

Before changing any layout, be able to open every dialog of the app from a test, screenshot it and
measure it. Without this, no later phase can prove it didn't break a dialog (permanent rule 2), and
the layout check of Phase 4 has nothing to run on. Changes no production code (except, if needed,
a `data-test` attribute to reach a dialog).

## Scope

- `client/e2e/dialogs.ts` (new): a registry of dialog "recipes".
- `client/e2e/layout.spec.ts` (new): the layout measurement, report-only in this phase.
- `client/e2e/visual.spec.ts`: baselines of the main dialogs.
- `client/playwright.config.ts`: fixtures the recipes need (audio files exist already).
- Not in scope: any `.vue` change other than `data-test` attributes.

## Tasks

- [ ] **0.1 Dialog registry.** `e2e/dialogs.ts` exports `DIALOGS: { id, file, open(page) }[]`, one
      entry per row of the inventory in [00-diagnosis.md](../00-diagnosis.md), and
      `openDialog(page, id)` that runs the recipe and returns the dialog card locator
      (`.q-dialog .q-card`). A recipe starts from `openApp`/`explorerAt` (`e2e/helpers.ts`) and
      reaches the dialog the way a user would. Dialogs that need state (a project with a clip, a
      selected track) build it in the recipe and clean it up after (the visual baselines expect an
      empty hub and Library; see `e2e/screens.spec.ts` for how the Edit test cleans up).
      Dialogs that can't be opened without an external service (platform login, update notice)
      are listed with `open: null` and a reason; aim for none.
- [ ] **0.2 Layout probe.** `e2e/layout.ts` exports `measureLayout(card)` returning the violations
      described in [01-target.md §4](../01-target.md#4-what-the-build-checks-phase-4): sideways
      overflow (body and every scrolling descendant), toggle segments and dense fields taller than
      `--control-h + 4`, card outside the viewport. Unit-check it on the Edit export dialog: it must
      report nothing at `e03f76b` and must report the overflow on `0e953ca`
      (`git stash`/worktree, rebuild, run, note the result).
- [ ] **0.3 Report-only layout spec.** `e2e/layout.spec.ts` opens every dialog of the registry at
      1400×900 and at 1024×700 and **writes** the violations to
      `client/test-results/layout-report.json` without failing. Record the summary (dialogs with
      violations, by kind) in the execution notes: it is the starting point of Phase 5.
- [ ] **0.4 Visual baselines of dialogs.** In `e2e/visual.spec.ts`, a screenshot of the card (not
      the page) for the main dialogs: Edit export, one Qt tool dialog (`QtConvertDialog`), Smart
      rules, Playlist node, Settings, Tag editor, Exit. Masks for dynamic text (paths, dates)
      as the existing `dynamic(page)` does. macOS only, like the screens.
- [ ] **0.5 Screenshot helper for notes.** `e2e/helpers.ts` gains
      `shotDialog(page, id, path)` (opens via the registry, screenshots the card to `path`).
      Document in the README "Verifying a change" how to use it from a throwaway spec.
- [ ] **0.6 Full run** green: `npx playwright test` (all files), visual baselines committed.

## Done criteria

- [ ] Every row of the inventory has a recipe that opens it (or `open: null` with a reason the
      user agreed to).
- [ ] `layout-report.json` is produced and summarized in the notes.
- [ ] The probe reports the `0e953ca` overflow and nothing on the fixed dialog.
- [ ] Visual baselines of the 7 main dialogs committed; full Playwright run green; vue-tsc,
      ESLint, vitest green.

## How to verify

The commands of the README ("Verifying a change"). Look at the generated report and at
`client/e2e/visual.spec.ts-snapshots/`.

## Risks and rollback

- Recipes are brittle when they depend on text: prefer roles, labels and `data-test`. Each recipe
  is independent, so a broken one is fixed alone.
- Recipes that leave state behind break later tests (visual baselines). Every recipe cleans up.
- Only test files change: rollback is reverting the commit.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
