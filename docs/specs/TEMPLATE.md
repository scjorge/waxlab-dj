# <Feature name>

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first"). Half a
page. Once the feature is merged, its tests are the living spec; this file is not kept up to date.

## What the user can do

One or two sentences, from the user's point of view.

## Behavior

- The normal flow, step by step.
- What is written to disk, where, and what happens to the originals.

## Failure cases

Each one becomes a test (use-case test with `FaultFs` / a fake `Transcoder` where it applies):

- Disk full or permission denied midway:
- Cancelled midway:
- The destination already exists (Skip / Replace / KeepBoth):
- Windows / macOS / Linux differences (case-insensitive disks, reserved names, external drives):

## Layers touched

- `waxlab-app`: use case and events
- `waxlab-ui`: handler and contract
- Frontend: store, logic, view, i18n (en + pt-BR)

## Acceptance criteria

- [ ] ...
