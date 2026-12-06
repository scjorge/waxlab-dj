# Layout refactor: one layout system for the frontend

> **Goal:** a dialog or panel that overflows sideways, stretches its buttons or cuts its labels
> can't reach `develop` again. Like the file-safety premise (CLAUDE.md), this is guaranteed by
> shared components, tokens and checks in the build, not by someone remembering.

This is the living guide of the layout refactor. Every work session (human or AI) starts by reading
this file, works on the current phase, and when it finishes a task checks it off in the phase file
and updates the status panel below **in the same commit** as the change.

The trigger: the Edit export dialog (commit `0e953ca`) shipped with 1110 px of content in a 534 px
box and 56 px tall toggles, fixed in `e03f76b`. Nothing in the build could have caught it.

## Status panel

Legend: ⬜ not started · 🔄 in progress · ✅ done · ⏸️ paused

| Phase | Name | Size | Status | Progress | Done on (commit) |
|---|---|---|---|---|---|
| 0 | [Safety net: every dialog opens in a test](phases/phase-0-safety-net.md) | M | ✅ | 6/6 · 28 of 30 recipes open (2 dialogs unreachable in the app) | 2026-12-05 |
| 1 | [Tokens and the written rule](phases/phase-1-tokens-and-rules.md) | S | ✅ | 5/5 · done before Phase 0, on request · 5 dialog sizes (2xl added) | 2026-12-05 (`fe17b8e`, closed in the next commit) |
| 2 | [Layout components (`components/ui/`)](phases/phase-2-ui-components.md) | M | ✅ | 7/7 | 2026-12-05 |
| 3 | [Reference migration: the Edit export dialog](phases/phase-3-reference-migration.md) | S | ✅ | 4/4 | 2026-12-05 |
| 4 | [Guards in the build](phases/phase-4-guards.md) | M | 🔄 | 6/6 · waiting for CI on the 3 systems | — |
| 5 | [Migrate every dialog](phases/phase-5-migrate-dialogs.md) | L | 🔄 | 6/6 · every dialog on `components/ui/`, baseline empty · waiting for CI on the 3 systems | — |
| 6 | [Screens, panels and inline styles](phases/phase-6-screens-and-inline-styles.md) | L | 🔄 | 6/6 · 0 static pixel styles, 0 gutters, rules on every file, baseline empty · waiting for CI on the 3 systems | — |
| 7 | [Close: empty baselines, measure again](phases/phase-7-close.md) | S | 🔄 | 3/4 · measured, scaffolding gone · 7.4 (archive the plan) once CI is green | — |

**Current phase:** 4 (Phases 0–3 are closed; Phase 1 was done first, on request). Sizes: S = up to a day of work, M = a few days, L = a week or more.

## How to use this guide

1. Read [00-diagnosis.md](00-diagnosis.md) (the "before", with the inventory of every dialog) and
   [01-target.md](01-target.md) (the tokens, the components and their API, the rules).
2. Open the current phase in [`phases/`](phases/). Each phase has: goal, scope, tasks as a
   checklist, done criteria, how to verify, risks and rollback, execution notes.
3. Work one task at a time, one commit per task. When a task is done:
   - check it off (`- [x]`) in the phase file;
   - write in **Execution notes** what was done, decisions and surprises (date, commit);
   - update **Progress** in the panel above;
   - when a dialog or screen is migrated, update its row in the inventory of
     [00-diagnosis.md](00-diagnosis.md) (status column).
4. A phase becomes ✅ only when **all** its done criteria are checked.
5. Phases run in order. Inside Phase 5 and 6 the batches are independent: two sessions may take
   two different batches at the same time, never the same files.

## Permanent rules (from now on)

1. **No new layout debt.** New dialogs and panels use the `components/ui/` components as soon as
   they exist (Phase 2). Until then, follow [01-target.md](01-target.md) by hand: CSS grid or flex
   with `gap`, no `q-col-gutter-*` / `q-gutter-*` inside a scrolling area, no `spread` on toggles.
2. **Every visual change comes with a screenshot**, before and after, in the commit or PR. Take it
   with Playwright against the release binary (see "How to verify" in each phase), never by asking
   the user to look.
3. **A refactor doesn't change how a screen looks** unless the task says so. When a migration
   changes a dialog on purpose (a width snapped to a token, for example), the execution notes say
   what changed and show both screenshots.
4. **Baselines only shrink.** The lists of files exempt from a check (Phase 4) may lose entries,
   never gain them, like `scripts/size-baseline.json`.
5. Everything in CLAUDE.md still holds: i18n in both languages, file size limits, no duplication,
   vue-tsc, ESLint with `--max-warnings 0`, vitest and Playwright green.

## Document map

| Document | Content |
|---|---|
| [00-diagnosis.md](00-diagnosis.md) | The state today, with numbers, and the inventory of every dialog (with a status column) |
| [01-target.md](01-target.md) | Tokens, the `components/ui/` components and their API, the rules, what the checks enforce |
| [phases/](phases/) | One page per phase, with its checklist |

Architecture decisions taken along the way go to `docs/decisions/NNN-<title>.md` (CLAUDE.md,
"Decision record"). Phase 1 writes the first one.

## Strategy

Gradual replacement (*strangler*), never a rewrite: the components are born next to the old
markup, dialogs move over one batch at a time, and each batch removes its files from the baselines.
The app works and can ship at the end of every task.

## Verifying a change (all phases)

```bash
cd client && npx vue-tsc --noEmit -p . && npx eslint --max-warnings 0 src && npx vitest run && npx vite build && cd ..
touch crates/waxlab-ui/src/lib.rs   # the frontend is embedded in the binary
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo build --release -p waxlab-dj --offline
cd client && npx playwright test     # e2e + visual baselines (macOS) + layout checks (from Phase 0)
cd .. && node scripts/check-size.mjs && scripts/check-duplication.sh && node scripts/check-layout-baseline.mjs
```

Screenshots for the execution notes: a throwaway spec in `client/e2e/` (deleted after use) that
calls `shotDialog(page, id, path)` from `e2e/helpers.ts` with a path outside the repo. It opens the
dialog with its recipe of `e2e/dialogs.ts`, screenshots the card and undoes what the recipe left:

```ts
import { test } from '@playwright/test';
import { DIALOGS } from './dialogs';
import { shotDialog } from './helpers';
for (const d of DIALOGS.filter((d) => d.open)) {
    test(d.id, ({ page }) => shotDialog(page, d.id, `/tmp/before/${d.id}.png`));
}
```

`npx playwright test e2e/layout.spec.ts` writes the probe's findings for every dialog to
`client/test-results/layout-report.json`.
