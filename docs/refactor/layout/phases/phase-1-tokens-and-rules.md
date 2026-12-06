# Phase 1: Tokens and the written rule

**Status:** ⬜ · **Size:** S · **Depends on:** Phase 0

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

- [ ] **1.1 Confirm the values.** Check the proposed tokens of [01-target.md §1](../01-target.md#1-tokens-clientsrcstyletokensscss)
      against the inventory and the Phase 0 report: dialog widths (400 / 480 / 640 / 800), control
      height (32 / 24), gaps. Map every dialog of the inventory to a size and write the mapping as
      a new "Size" column in the inventory. A dialog that fits no size is a decision for the user:
      ask, don't add a fifth size silently.
- [ ] **1.2 Add the tokens** to `tokens.scss` (`--control-h`, `--control-h-sm`, `--form-gap`,
      `--section-gap`, `--dialog-sm|md|lg|xl`, `--dialog-max-h`) and extend its comment block with
      a "LAYOUT" part (the rules of [01-target.md §3](../01-target.md#3-rules) in 6–8 lines).
      Nothing uses them yet, so screens don't change: the visual baselines must still pass.
- [ ] **1.3 ADR** `docs/decisions/001-layout-system.md`: context (the `0e953ca` bug, 9 widths,
      127 gutters, no dialog in tests), decision (tokens + `components/ui/` + lint + layout test,
      baselines that only shrink), consequences (new dialogs must use the components; migration in
      batches; Quasar gutter classes allowed only outside scrolling areas until Phase 6).
- [ ] **1.4 CLAUDE.md "Layout" section**, 6–10 lines under "Frontend": the rules, a pointer to
      `tokens.scss`, `components/ui/` and this plan, and that every visual change brings
      before/after screenshots. Keep the style of the file (short, imperative).
- [ ] **1.5 Verify**: the full verification of the README; visual baselines unchanged.

## Done criteria

- [ ] Tokens in `tokens.scss`, documented in its comment block.
- [ ] Every dialog of the inventory has a size (or a user decision recorded in the notes).
- [ ] ADR 001 and the CLAUDE.md section committed.
- [ ] Visual baselines and all checks green, no visible change.

## How to verify

README, "Verifying a change". `git diff` shows only tokens, docs and CLAUDE.md.

## Risks and rollback

- Low risk: no component uses the tokens yet. Rollback is reverting the commits.
- The CLAUDE.md text is read by every session: keep it consistent with [01-target.md](../01-target.md).
  If one changes later, the other changes in the same commit.

## Execution notes

- 2026-12-05 — Phase created (plan only, nothing executed).
