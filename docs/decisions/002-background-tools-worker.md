# 002 — Batch tools run in a background worker process, one at a time

**Status:** proposed · 2026-12-06 (spec: `docs/specs/background-tools.md`)

## Context

The batch tools (Converter, Loudness, Renamer, Repair, Analyzer, AutoTag), started from the
Tools tab or from the Tag tab dialogs, run inside the window's process through the `JobRunner`
(`waxlab-app/src/jobs.rs`). Closing the app kills a batch midway. Each file stays intact thanks to
the atomic writes, but nothing records which files were done, and the progress lives only in
memory.

Transfers already solve this. `waxlab-dj --transfer-worker` is a detached process with:
- a lock file, so only one instance runs;
- a local socket (a named pipe on Windows) the window connects to and reconnects to;
- jobs and items stored in SQLite, marked "interrupted" after a crash;
- an exit after 60 s idle.

It also updates the library database itself (the `SyncCallback` in `waxlab-dj/src/main.rs`).

Running two batch tools at once is unsafe even when each one is correct on its own. A Renamer run
changes the paths that a Converter run, started earlier with the old list, still expects to find.
A queue does not fix this either: a queued job holds the paths of the moment it was submitted.

## Decision

1. **One tools worker process**, `waxlab-dj --tools-worker`, built like the transfer worker. There
   is no process per tool: that would mean several locks, sockets and copies of the AI models, and
   no simple way to keep the tools from overlapping.
2. **One batch tool at a time, with no queue.** While a batch runs, the other tools cannot start,
   and the window says which tool is running and how far along it is. The next batch is set up
   after this one ends, with the paths as they are then, so no job ever holds a stale file list.
3. **The worker infrastructure is shared.** The lock, the socket or pipe framing, the detached
   spawn, the idle exit and the marking of interrupted jobs move from `waxlab-transfer` into one
   reusable module. Transfers move onto it first, with no change in behavior.
4. **The tool job store is persistent,** in its own SQLite file (`tools.db`, next to
   `transfers.db`), not in the library database. It holds the typed request, the status, the progress and
   one row per file with its result. An interrupted job can be resumed: the files already done are
   skipped. A job can have millions of files, so the store is built for that: counts per status
   kept in the job row (never a `COUNT(*)` per refresh), keyset paging on an index, progress events
   throttled, and old jobs pruned.
5. **File claims work across processes.** The in-memory `Claims` (`claims.rs`) becomes a store that
   the transfer worker, the tools worker and single-file edits in the window all share, so a
   transfer cannot move a file a tool is writing, and a tag save cannot race a batch.
6. **The window stays the interface.** It relays the worker's typed events to the websocket, so the
   tool screens keep their current events.
7. **Out of scope:** Edit screen exports, Stems (it runs on one track at a time, from the Edit
   screen) and the library scan stay in the window. They are not batch tools over the user's files.

## Consequences

- A batch survives closing the window, and a crash or power loss leaves a resumable job instead of
  a half-done batch with no record.
- Only one batch tool can run at a time. This costs little, because the Analyzer, Converter and
  Loudness already use every core.
- The tools worker and the window write the library database together: it must run in WAL mode
  with a busy timeout, and this gets a test.
- A file that disappeared before its turn (moved by a transfer or by hand) gets a per-file "not
  found" result, and the batch goes on. Nothing is written in its place.
- The architecture test gives the shared worker module a layer, and the build keeps blocking any
  other way of spawning processes (`waxlab_media::command`).
