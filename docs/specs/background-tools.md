# Batch tools in the background

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first"). The
architecture decision is ADR 002 (`docs/decisions/002-background-tools-worker.md`).

## What the user can do

Start a batch tool (Converter, Loudness, Renamer, Repair, Analyzer, AutoTag), from the Tools
tab or from a Tag tab dialog, and keep working, switch screens or close the app. The batch goes on
in the background, as transfers do. When the app opens again, it shows the batch's progress, or
offers to resume it if it was interrupted.

## Behavior

- Starting a batch sends its typed request to the tools worker. The worker is started if it is not
  running. The window shows progress, the log and the result as it does today.
- **One batch tool at a time, no queue.** While one runs, Start is disabled in every other tool,
  in both tabs, with a notice such as "Renamer running (40%)" that links to the running batch.
  Stop works as today.
- **The screen is freed at once, as with transfers.** Start closes the tool's dialog (Tag tab) or
  leaves the tool screen usable (Tools tab); the user can go to any screen. Reopening the tool
  while its batch runs shows that batch's progress and Stop, not a new form.
- **A jobs icon in the top bar**, next to the transfers icon (`App.vue`) and behaving like it:
  a circular progress with the percentage while a batch runs, a badge, amber when a job needs
  attention (failures, interrupted), and a click that opens the panel. It is visible on every
  screen.
- **A floating pill and a panel**, like `TransferDock`: while a batch runs, a pill shows the tool,
  the current file, the percentage and the ETA; clicking it, or the icon, opens the **Background
  tasks** panel. The panel lists the running batch and the recent ones (finished, stopped,
  interrupted), each with its counts (done, skipped, failed, not found), with Stop, Resume and
  Clear. The pill and panel parts that transfers already have become shared components, not a
  copy (CLAUDE.md, "No repetition").
- **Job log:** opening a job shows its tracks, one row per file, with the file name, the folder,
  the status and the message (the error, or what changed: new name, detected BPM/key, gain
  applied…). It can be filtered by status (only failures, for example) and searched by name, and
  it follows the running batch live.
- **Built for millions of rows.** A job may cover a whole library:
  - the list is paged by the backend (keyset paging on `(job_id, seq)`, 200 rows per page) and
    the panel shows it with a virtual scroll: never the whole list in memory or on the wire;
  - the filter and the search run in the database, on an index, not in the client;
  - the counts per status are kept in the job row as files finish, so the header never runs a
    `COUNT(*)` over millions of rows;
  - progress reaches the window throttled (at most a few events per second, with the counts and
    the latest files), never one event per file;
  - the jobs and their rows live in their own database, `tools.db` in the app data folder, as
    transfers use `transfers.db`: the log never grows the library database, and pruning it never
    locks the library;
  - **clearing a job** (one job, or "clear finished") deletes its rows with it (`ON DELETE
    CASCADE`), and the space is reclaimed. A running job cannot be cleared;
  - retention: the rows of the last jobs are kept in full; older jobs keep only their summary and
    their failed rows, then are removed, as the transfer log does (`LOG_RETENTION_DAYS`, a
    maximum number of jobs). The database space is reclaimed after pruning.
- Closing the window does not stop the batch. The worker exits 60 s after it has nothing to do and
  no window is connected.
- Files are written exactly as today: atomic writes, nothing overwritten unless asked, and the
  conflict policy chosen in the tool. Each finished file is recorded right away in the job store.
- Library updates (Analyzer results, renamed or converted paths) are written by the worker as each
  file finishes, as the transfer worker does.
- **Single-file edits** in the Tag tab (saving one track's tags) check the shared file claims. If
  the file belongs to the running batch, the user is told and the save waits for that file, instead
  of two writes racing.

## Failure cases

Each one becomes a test (`FaultFs`, a fake `Transcoder`, a worker killed on purpose):

- **The app is closed midway:** the batch goes on; reopening shows its live progress.
- **The worker is killed or the power fails midway:** every file is either intact or complete
  (never half written under the final name). The job shows as interrupted; Resume skips the files
  already done and redoes the one in progress from its original.
- **Disk full or permission denied on a file:** that file fails with a clear message, the batch
  goes on, and the original is intact.
- **Cancelled midway:** the file in progress is rolled back (the temp file is removed) and the
  files already done stay done. The job shows as stopped.
- **A file disappeared before its turn** (moved by a transfer, renamed by hand, drive
  disconnected): a per-file "not found" result; nothing is written at the old path.
- **A transfer targets a file the batch is writing:** the shared claims make one of them wait.
  Neither writes a half file.
- **A second batch is started anyway** (two windows, a stale button): the worker refuses it with a
  typed "a batch is already running" error, shown translated.
- **The worker cannot start or the socket breaks:** the window shows an error event and does not
  fall back to running the batch in its own process. It reconnects when the worker is back.
- **A job with millions of files:** opening the log, scrolling, filtering by status and
  searching stay fast (each page answers within a time limit in the test, with a generated job of
  one million rows), and the window's memory does not grow with the job's size.
- **Windows / macOS / Linux:** named pipe on Windows, Unix socket elsewhere (with the short-path
  fallback the transfer worker already has); the detached process survives closing the window on
  each OS; case-insensitive disks for the Renamer.

## Layers touched

- New shared worker module: lock, IPC framing, detached spawn, idle exit, interrupted marking.
  `waxlab-transfer` moves onto it first, with no change in behavior.
- `waxlab-app`: the tool job store, cross-process file claims, the tools worker entry, each tool's
  use case unchanged behind it.
- `waxlab-ui`: handlers send to the worker and relay its events; regenerated contract.
- `waxlab-dj`: the `--tools-worker` entry point.
- Frontend: store and panel for background tasks with the paged job log (virtual scroll, status
  filter, search), Start disabled while a batch runs, i18n (en + pt-BR).

## Acceptance criteria

- [ ] Starting a batch frees the screen at once (the dialog closes), and the jobs icon in the top
      bar shows its progress on every screen; clicking it opens the Background tasks panel.
- [ ] A batch started in either tab keeps running after the window closes, and its progress shows
      when the app reopens.
- [ ] Only one batch tool runs at a time: the other tools' Start is disabled with a notice, and
      the worker refuses a second batch with a typed error.
- [ ] Killing the worker midway leaves every file intact or complete, and Resume finishes the
      batch without redoing finished files.
- [ ] Cancel removes the in-progress temp file and keeps the finished files.
- [ ] A file missing at its turn gets a "not found" result and the batch goes on.
- [ ] A transfer and a batch never write the same file at the same time (shared claims).
- [ ] The job log lists each track with its status and message, filters by status, searches by
      name and follows the running batch.
- [ ] With a generated job of one million rows, each log page and filter answers within the test's
      time limit, and only one page is in the window at a time.
- [ ] Clearing a job deletes all of its rows from `tools.db`; a running job cannot be cleared.
- [ ] Old jobs are pruned to their summary and failed rows, then removed, by the retention rules.
- [ ] A single-file tag save on a file of the running batch waits instead of racing.
- [ ] The window and the worker write the library database together without "database is locked"
      errors.
- [ ] Transfers behave exactly as before after moving onto the shared worker module (their tests
      pass unchanged).
- [ ] An e2e test covers starting a batch, closing and reopening the page, and seeing it finish.
- [ ] CI is green on Windows, macOS and Linux.
