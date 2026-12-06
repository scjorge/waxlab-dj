# 003. Exporting and syncing to other apps: the `waxlab-export` crate

## Context

The library will be exported to and synced with other apps: M3U files and Apple Music first,
then Rekordbox, Serato, djay, Engine DJ and Traktor (spec `docs/specs/library-export.md`). Each
target is different (files we write, an XML, an app driven by scripting), but they share most of
the work: turn a selection of the library into a tree of playlists with tracks, tell what changed
since the last sync, give names every OS accepts, and compare the plan with what the target has.

`waxlab-transfer` copies audio files to a drive; exporting writes no audio file, it publishes
lists and references, so it does not belong there. `waxlab-playlist` only reads and writes M3U
text.

## Decision

- A new crate, **`waxlab-export`**, layer 2 (domain and adapters):
  - pure rules, testable without IO: the plan from a selection, fingerprints and pending changes,
    portable unique names, the M3U8 text, the diff between the plan and a target's state;
  - one port per kind of target that is an app (`MusicDriver` for Apple Music first), with its
    adapter. The Apple Music adapter drives Music with AppleScript through `waxlab_media::command`
    and `output_with_timeout`, and is compiled only on macOS (`cfg(target_os = "macos")`).
- Targets that are files (M3U now, Rekordbox XML later) are written by the use case in
  `waxlab-app` through `waxlab-fs`, as every disk change. `waxlab-export` uses only the name
  rules of `waxlab-fs` (`sanitize_component`) and writes nothing.
- The use case, the destinations and their sync state (ids, fingerprints, the path → Music id
  cache) live in `waxlab-app/src/export/` and the library database. Syncs are jobs of `tools.db`
  with phases, holding the batch slot (ADR 002).
- The backend tells the frontend which destination types this OS supports.

## Consequences

- A new target is a new adapter (or a file format) on the same plan and diff: the selection, the
  pending changes, the jobs and the screen are shared.
- `waxlab-export` gets its layer in `crates/waxlab-test-support/tests/architecture.rs`.
- The Apple Music adapter can't run in CI on Windows and Linux, and not even on macOS without the
  Automation permission: the use case is tested with a fake `MusicDriver`, and the AppleScript is
  kept small (one script per operation, batch in, ids out) and checked by hand on a Mac.
