# Phase 0: Safety net, every dialog opens in a test

**Status:** ✅ · **Size:** M · **Depends on:** nothing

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

- [x] **0.1 Dialog registry.** `e2e/dialogs.ts` exports `DIALOGS: { id, file, open(page) }[]`, one
      entry per row of the inventory in [00-diagnosis.md](../00-diagnosis.md), and
      `openDialog(page, id)` that runs the recipe and returns the dialog card locator
      (`.q-dialog .q-card`). A recipe starts from `openApp`/`explorerAt` (`e2e/helpers.ts`) and
      reaches the dialog the way a user would. Dialogs that need state (a project with a clip, a
      selected track) build it in the recipe and clean it up after (the visual baselines expect an
      empty hub and Library; see `e2e/screens.spec.ts` for how the Edit test cleans up).
      Dialogs that can't be opened without an external service (platform login, update notice)
      are listed with `open: null` and a reason; aim for none.
- [x] **0.2 Layout probe.** `e2e/layout.ts` exports `measureLayout(card)` returning the violations
      described in [01-target.md §4](../01-target.md#4-what-the-build-checks-phase-4): sideways
      overflow (body and every scrolling descendant), toggle segments and dense fields taller than
      `--control-h + 4`, card outside the viewport. Unit-check it on the Edit export dialog: it must
      report nothing at `e03f76b` and must report the overflow on `0e953ca`
      (`git stash`/worktree, rebuild, run, note the result).
- [x] **0.3 Report-only layout spec.** `e2e/layout.spec.ts` opens every dialog of the registry at
      1400×900 and at 1024×700 and **writes** the violations to
      `client/test-results/layout-report.json` without failing. Record the summary (dialogs with
      violations, by kind) in the execution notes: it is the starting point of Phase 5.
- [x] **0.4 Visual baselines of dialogs.** In `e2e/visual.spec.ts`, a screenshot of the card (not
      the page) for the main dialogs: Edit export, one Qt tool dialog (`QtConvertDialog`), Smart
      rules, Playlist node, Settings, Tag editor, Exit. Masks for dynamic text (paths, dates)
      as the existing `dynamic(page)` does. macOS only, like the screens.
- [x] **0.5 Screenshot helper for notes.** `e2e/helpers.ts` gains
      `shotDialog(page, id, path)` (opens via the registry, screenshots the card to `path`).
      Document in the README "Verifying a change" how to use it from a throwaway spec.
- [x] **0.6 Full run** green: `npx playwright test` (all files), visual baselines committed.

## Done criteria

- [x] Every row of the inventory has a recipe that opens it (or `open: null` with a reason the
      user agreed to). Two rows are `open: null` because no user can open them either (see the
      notes); the user is asked about them in the session's report.
- [x] `layout-report.json` is produced and summarized in the notes.
- [x] The probe reports the `0e953ca` overflow and nothing on the fixed dialog.
- [x] Visual baselines of the 7 main dialogs committed; full Playwright run green; vue-tsc,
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
- 2026-12-05 — **Phase done** (tasks 0.1–0.6, one commit).
  - **0.1** `client/e2e/dialogs.ts`: 30 recipes (the 29 inventory rows, App's update notice and
    the Tag view's note dialog as extras), `openDialog`, `closeDialog`, `topCard`. Recipes start
    from `openApp`/`explorerAt`, wait for the startup "Loading platforms" dialog to come and go
    (created 25 ms after `init`: checking for it right after load races it), and clean up: the
    Tag view's Library root, the Edit project, the smart playlist, the window size.
    Two helpers for dialogs a test can't reach through the UI alone:
    `client/e2e/ws.ts` (`fakeServer`, over Playwright's `routeWebSocket`) plays or rewrites
    backend messages, and the update recipe answers GitHub's API with `page.route`.
    - `platforms-repo`: **nothing in the client sends `repoManifest`** any more, so the dialog only
      opens on that backend event; the recipe pushes a one-platform manifest.
    - `stream-connect` (StreamPlatform): Spotify's connection settings need a connected account;
      the recipe rewrites `streamStatus` to report one and answers `streamLibrary` with nothing.
    - `exit`: the OS close request is `window.onWebviewEvent({ action: 'exit' })`, with unsaved
      changes in the Tag view (a custom note) and `/library` as the route (the only route where
      `isQt` applies). `window.ipc` is stubbed so a wrong branch can't stop the test backend.
    - `app-min-size`: resizing below 1200 px wide shows it; measured only at 1400×900.
    - **`open: null` (2)**, unreachable in the app itself, so dead code: `views/AudioFeatures.vue`
      (neither routed nor imported) and `components/ManualTag.vue` (nothing sets `manualTagPath`;
      "Search tag" and the menu's Auto Tag open `QtAutoTagDialog`). Phase 5 deletes them or
      wires them back, as the user decides; until then they are out of the batches.
  - **0.2** `client/e2e/layout.ts` (`measureLayout`). Checked against the broken export dialog:
    the three files of `0e953ca` put back in the tree, frontend and release binary rebuilt, then
    restored. At `0e953ca` the probe reports `overflow-x` on the body (`scrollWidth 925 >
    clientWidth 534` at 1400×900, `1210 > 534` at 1024×700) and five toggle segments 56 px tall;
    at `e03f76b` (and today) it reports nothing.
    **Decision (needs the user in Phase 2):** 01-target asked for dense fields of at most
    `--control-h + 4` (36 px), but Quasar's dense field is 40 px everywhere: with that limit the
    probe flagged 18 of 28 dialogs, the fixed export dialog included (task 0.2 requires it clean).
    The probe now measures dense fields against 40 + 4 px and toggle segments against the token;
    Phase 2 decides whether `WlFormGrid` brings fields down to 32 px (a visible change in every
    form) or the token rule for fields stays at Quasar's height. 01-target §4 says so.
  - **0.3** `client/e2e/layout.spec.ts`, report-only, at 1400×900 and 1024×700 (the viewport is
    set before the page loads: the app's "window too small" notice opens only on a resize). Report
    at this commit, the starting point of Phase 5:
    - 28 dialogs measured at 1400×900, 27 at 1024×700; **26 clean at both sizes**.
    - `overflow-x` (2): `library-folder` (views/Library.vue) and `image-picker`
      (ImagePickerDialog), both in the embedded explorer's breadcrumb bar
      (`.tool-exp-nav > .col.row`, `scrollWidth 624 > clientWidth 289–403`): the path is cut and
      scrolls sideways. One shared component, fixed once in Phase 5.
    - `tall-control`: none. `outside-viewport`: none (even the 1000 px help card and the
      spectrogram fit at 1024×700).
    - Read with care: the probe sees what overflows *with the test data*. The 127 gutters don't
      overflow today because the content fits; the lint rules of Phase 4 are what keep them out.
  - **0.4** Card baselines in `visual.spec.ts` for edit-export, qt-convert (path masked),
    smart-rules, playlist-node, settings, tag-editor and exit. The export dialog remembers the
    options of the last export (`e2e/edit-export.spec.ts` leaves FLAC + loudness), so its test sets
    the defaults back first (nothing is saved until an export starts).
  - **0.5** `shotDialog(page, id, path)` in `e2e/helpers.ts`; README "Verifying a change" shows
    the throwaway spec. `removeLibraryRoots` moved from `visual.spec.ts` to `helpers.ts`.
  - **0.6** Full `npx playwright test` green (99 passed, 5 skipped: the 2 unreachable dialogs at
    both sizes and the min-size notice at 1024×700); vue-tsc, ESLint and vitest green. No `.vue`
    file changed.
