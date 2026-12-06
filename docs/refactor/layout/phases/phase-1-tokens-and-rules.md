# Phase 1: Tokens and the written rule

**Status:** ✅ · **Size:** S · **Depends on:** Phase 0 (done before it, see the notes)

## Goal

Turn the target ([01-target.md](../01-target.md)) into shared values and a rule every session reads:
the tokens that were missing, a decision record, and a "Layout" section in CLAUDE.md. No screen
changes in this phase.

## Scope

- `client/src/style/tokens.scss`: new tokens and their comment block.
- `client/src/style/app.scss`: the global `.wl-span-all` helper.
- `docs/decisions/001-layout-system.md` (new).
- `CLAUDE.md`: a short "Layout" section under "Frontend".

## Tasks

- [x] **1.1 Confirm the values.** Check the proposed tokens of [01-target.md §1](../01-target.md#1-tokens-clientsrcstyletokensscss)
      against the inventory and the Phase 0 report: dialog widths (400 / 480 / 640 / 800), control
      height (32 / 24), gaps. Map every dialog of the inventory to a size and write the mapping as
      a new "Size" column in the inventory. A dialog that fits no size is a decision for the user:
      ask, don't add a fifth size silently.
- [x] **1.2 Add the tokens** to `tokens.scss` (`--control-h`, `--control-h-sm`, `--form-gap`,
      `--section-gap`, `--dialog-sm|md|lg|xl` (+ `2xl`, decided in 1.1), `--dialog-max-h`) and extend its comment block with
      a "LAYOUT" part (the rules of [01-target.md §3](../01-target.md#3-rules) in 6–8 lines).
      Nothing uses them yet, so screens don't change: the visual baselines must still pass.
- [x] **1.3 ADR** `docs/decisions/001-layout-system.md`: context (the `0e953ca` bug, 9 widths,
      127 gutters, no dialog in tests), decision (tokens + `components/ui/` + lint + layout test,
      baselines that only shrink), consequences (new dialogs must use the components; migration in
      batches; Quasar gutter classes allowed only outside scrolling areas until Phase 6).
- [x] **1.4 CLAUDE.md "Layout" section**, 6–10 lines under "Frontend": the rules, a pointer to
      `tokens.scss`, `components/ui/` and this plan, and that every visual change brings
      before/after screenshots. Keep the style of the file (short, imperative).
- [x] **1.5 Verify**: the full verification of the README; visual baselines unchanged.

## Done criteria

- [x] Tokens in `tokens.scss`, documented in its comment block.
- [x] Every dialog of the inventory has a size (or a user decision recorded in the notes).
- [x] ADR 001 and the CLAUDE.md section committed.
- [x] Visual baselines and all checks green, no visible change.

## How to verify

README, "Verifying a change". `git diff` shows only tokens, docs and CLAUDE.md.

## Risks and rollback

- Low risk: no component uses the tokens yet. Rollback is reverting the commits.
- The CLAUDE.md text is read by every session: keep it consistent with [01-target.md](../01-target.md).
  If one changes later, the other changes in the same commit.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
- 2026-12-05 — **Tasks 1.1–1.5 done, before Phase 0** (the user asked for this phase alone, with
  little quota left). Phase 0's report was only meant to help task 1.1; the sizes were mapped from
  the inventory widths instead (inline and scoped CSS), and Phase 0 still measures the dialogs whose
  width the markup doesn't show.
  - **1.1** New "Size" column in the inventory of [00-diagnosis.md](../00-diagnosis.md). Proposed
    values kept: sm 400, md 480, lg 640, xl 800. Three "Width today" cells corrected (image picker
    980, dev tools 900, stream platform 760 / 640–800: set in scoped CSS).
  - **Waiting for the user** (the phase stays 🔄 until answered): dialogs that fit no size.
    Between md and lg: `Settings` and `TagEditorDialog` (513), `PlatformsRepo` (570). Wider than
    xl: `ImagePickerDialog` (980), `DevTools` (900), the help card of `HelpButton`. Options: snap
    each to the nearest size, or add one wider size (for example `--dialog-2xl` 960 for pickers
    and viewers). The views of batch 5.5 are sized after Phase 0 measures them.
  - **1.2** Tokens `--control-h`, `--control-h-sm`, `--form-gap`, `--section-gap`,
    `--dialog-sm|md|lg|xl`, `--dialog-max-h` and a LAYOUT block in the comment of `tokens.scss`;
    `.wl-span-all` in `app.scss`. Nothing uses them yet.
  - **1.3** `docs/decisions/001-layout-system.md`.
  - **1.4** CLAUDE.md, "Frontend" → "Layout" subsection.
  - **1.5** `vite build`, vitest (153) and `visual.spec.ts` (11 screens) green against the release
    binary: no visible change. vue-tsc / ESLint unaffected (only SCSS and docs changed).
- 2026-12-05 — **User decision, phase closed.** `Settings` and `TagEditorDialog` → `md`,
  `PlatformsRepo` → `lg`; a fifth size `--dialog-2xl` (960 px) for `ImagePickerDialog`, `DevTools`
  and the help card of `HelpButton`. Token added to `tokens.scss` (and its LAYOUT comment);
  CLAUDE.md, ADR 001, [01-target.md](../01-target.md) and the inventory updated to five sizes.
  `vite build` green; nothing uses the token yet, so no screen changes.
