# Library export and sync

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first"). Once the
feature is merged, its tests are the living spec; this file is not kept up to date. It builds on
background tools (`background-tools.md`, ADR 002) and standardize (`library-standardize.md`):
jobs in `tools.db` with phases, the Background tasks panel, Resume, one batch job at a time. The
new crate is ADR 003.

## What the user can do

In the Library tab, open the **Export & Sync** sub-tab, keep **destinations** (an M3U folder;
Apple Music on macOS; later Rekordbox, Serato, djay, Engine DJ, Traktor) and sync each one with
the whole library or a selection of playlists. Each destination shows its status, what changed
since the last sync, the details and history of past syncs, and offers Sync, Preview, Retry failed
and Stop. Syncs run in the background.

## Screen

The Library gets two sub-tabs, like Tools: **Collection** (today's screen) and **Export & Sync**
(route `/library/export`).

- **Left: the destinations list.** One card per destination: type icon, name, status badge and a
  line under it ("Synced 2 h ago · 3 playlists changed"). Badges:
  never synced · up to date · changes pending · synced with warnings · failed · running (with
  progress) · unavailable (folder or drive missing, Music permission denied). **Add destination**
  opens the type picker (only the types this OS supports; the backend says which).
- **Right: the selected destination**, in sections:
  1. **Header**: name, type, target (folder path / "Apple Music · folder WaxLab DJ") and the actions
     **Sync now**, **Preview**, **Stop** (while running), and a menu with Edit, Duplicate, Delete.
  2. **Status**: the badge in words, and **Pending changes**: playlists added, changed, removed and
     tracks to add since the last sync, each list expandable ("House 2026: 4 tracks added").
  3. **Last sync**: start, duration, result, and counts: playlists created / updated / removed /
     unchanged, tracks added / linked / missing / failed. **Retry failed** (only the failed items),
     **Open log** (the job in Background tasks), and the problems grouped by cause with their
     fix ("12 files not found: moved outside the app? Run Sync / Scan Library").
  4. **History**: the last 20 syncs (date, duration, result, counts); each one opens its log.
  5. **What goes**: the selection, editable here (below).
  6. **Options** of the destination type (below).
- An empty state explains destinations with one button per available type.

## Selection (every destination type)

- **Whole library** (one list, "Library") and **Playlists** (**None**, **All** or **Choose**) go
  together or alone; at least one of them is needed. Choose shows the playlist
  tree with checkboxes (tri-state for folders). A checked folder includes everything inside it,
  **now and later**: the folder is saved, not a snapshot, so a playlist created in it later goes
  with the next sync. Same for All playlists.
- **Smart playlists are exported as normal playlists**: their rules are evaluated at sync time and
  the destination gets the resulting track list (a plain M3U, a plain Music playlist, never a Music
  smart playlist). A re-sync evaluates them again, so a changed result shows as a pending change.
- A selected playlist that was deleted in the app is removed from the destination on the next sync
  (only what this destination created, see each type). A missing selected folder shows a warning.

## Pending changes

A **fingerprint** per synced item is kept with the destination: for a playlist, its name, its
place in the tree and its ordered track paths; for the whole library, its track paths. Opening the
sub-tab compares them with the library database (it only checks whether each file is there) and fills Pending changes and
the badges. The library changes the app makes itself (renames, moves, Standardize) change the
fingerprints, so they show as pending too.

## Destination: M3U folder

- **Options**: folder; format **M3U8** (UTF-8, `#EXTM3U` and `#EXTINF` with duration, artist,
  title; default) or **M3U** (same content, `.m3u` name, for players that want it); paths
  **absolute** (default) or **relative to the folder** (for a drive that carries the music: a track
  on another drive keeps its absolute path and a warning); playlist folders as **subfolders**
  (default) or **flat** (`Folder - Playlist.m3u8`); the whole library as `Library.m3u8`.
- **Names are portable on every OS**: characters invalid on Windows, reserved names (`CON`,
  `NUL`…), trailing dots and spaces are replaced; names that collide (also only by case) get
  ` (2)`.
- **A manifest** (hidden, `.waxlab-export.json` in the folder, `is_safe_rewrite_temp`-style
  recognizable) lists each file this destination wrote with its hash. A sync:
  - writes only new and changed playlists, each with `write_atomic`;
  - a playlist no longer selected or deleted: its file is **moved to the trash**, and only if the
    manifest lists it and its hash still matches (a file the user edited is kept, with a warning);
  - never touches any other file; never deletes a folder that has anything it did not write;
  - updates the manifest atomically after the files, so an interrupted sync re-checks on the next.
- A file of the same name that the manifest does not list (not ours): the destination's conflict
  policy, **Skip** (default, warning) / **Replace** (atomic) / **KeepBoth**.
- **Preview** lists the files it would write, replace and trash, and writes nothing.
- Fast, but still a job: one phase, one row per playlist file (done / unchanged = skipped /
  failed) and the missing tracks of each in the row's message.

## Destination: Apple Music (macOS only)

- **Available only on macOS**: the adapter is built only there, and the backend lists the
  destination types it supports; the frontend never decides by user agent. If Music is not
  installed, the type shows as unavailable with why.
- **One-way: WaxLab DJ is the source.** Everything goes in a **folder playlist** in Music (default
  name "WaxLab DJ", an option) that mirrors the selection's tree. The playlists keep exactly the
  app's order. Duplicate tracks in a playlist are kept.
- **Ownership by id**: the persistent id Music gives each folder and playlist this destination
  created is stored. A sync updates those, recreates one the user deleted in Music, and removes the
  ones no longer selected. Changes made in Music to our playlists are overwritten (the screen says
  so). **Playlists outside our folder are never touched. No track is ever deleted from the Music
  library**: removing means taking it out of our playlists. Audio files are never written.
- **Tracks** are matched to Music by file location (a cache of path → Music track id), so a track
  already in Music is linked, not added again. Missing files are left out of Music and logged.
- **Whole library**: adds every library track to Music, plus a playlist "Library" in our folder
  (an option).
- **Refresh track info** (option, default on): tracks whose file changed since the last sync
  (tags edited, Standardize) get Music's `refresh`, so Music shows the new tags.
- **Phases** (the parent and child jobs of Standardize): 1 **Tracks** (add or link, in batches, one
  row per file), 2 **Playlists** (create, update, remove, one row per playlist; each playlist's
  count in Music is checked right after it is set, a mismatch is a warning). The plan (selection,
  fingerprints, what to do) is worked out before the phases, not as a phase of its own.
- Music is driven by AppleScript through `waxlab_media::command("osascript")` with
  `output_with_timeout`, in batches (about 100 files per call), so Stop is honoured between
  batches. Music opens if it is closed.
- **In the destination's editor** a notice explains two things (shown every time the destination is
  added or edited, in place of a checkbox before the first sync):
  - macOS asks once for permission to control Music ("WaxLab DJ wants to control Music");
  - if Music's "Copy files to Music Media folder when adding to library" is on, Music copies every
    added file to its own folder (more disk space). Turn it off in Music to keep files in place.
- **Preview** runs Plan only: the playlists it would create / update / remove and the tracks it
  would add.

## Jobs, retry, one at a time

- A sync is a job in `tools.db` (kind `export`) with the destination id in its request; M3U has one
  phase, Apple Music two (child jobs, as Standardize). The pill: "Sync · Apple Music · Tracks
  41%". The sub-tab and the Background tasks panel show the same job.
- **One batch job at a time**: a sync holds the batch slot (a Standardize renaming files while a
  sync reads paths would export wrong paths), and the Sync buttons say what is running.
- **Stop** ends the current phase; **Resume** goes on from it (finished phases and logged items are
  not done again). **Retry failed** starts a new sync limited to the failed items of the last one.
- The history comes from the jobs of the destination; clearing finished jobs in Background tasks
  keeps the last sync's summary on the destination.

## Failure cases

Each one becomes a test (use-case tests with `FaultFs` and a fake Music driver):

- **Disk full / permission denied midway (M3U)**: the files written are complete, the one failing
  is not left half-written (atomic), the manifest lists only what was written; the sync ends
  failed with the cause, and Retry failed writes the rest.
- **Destination folder or drive gone** at start: the destination is "unavailable", no job starts;
  gone midway: the remaining rows fail as not found, nothing else is touched.
- **Cancelled midway**: M3U stops between files; Apple Music between batches; Resume completes it.
- **The app or computer stops midway**: the job shows interrupted; Resume.
- **A file of the same name not ours**: Skip / Replace / KeepBoth as set; never overwritten
  without Replace.
- **A playlist file edited by the user**: not replaced and not trashed; a warning row.
- **Names**: invalid and reserved names, case-only collisions, very long names (cut, kept unique),
  on Windows, macOS and Linux.
- **Music**: not installed; permission denied (error -1743: "unavailable", with the button that
  opens System Settings › Privacy › Automation); Music quits or hangs midway (the batch times out,
  its rows fail, the sync goes on or stops after repeated failures); a playlist we own was deleted
  in Music (recreated); a track id in the cache no longer exists (matched again by location).
- **Tracks missing on disk**: kept in M3U lists (the drive may only be unplugged) with a warning,
  left out of Music; logged as not found in every type.
- **A renamed or moved playlist** (M3U): its file is written under the new name and the old file
  goes to the trash if it still holds what we wrote (the same file in another case, on a
  case-insensitive disk, is kept).
- **Two destinations on the same folder**, or one inside another's: refused when saving.

## Layers touched

- **`waxlab-export`** (new, layer 2, ADR 003): the pure part. Selection → plan (tree of
  playlists with tracks), fingerprints and pending changes, portable names, the M3U text, the
  diff between the plan and what a destination has. The `MusicDriver` port and its macOS adapter
  (AppleScript), compiled only on macOS.
- **`waxlab-app/src/export/`**: destinations (stored in the library database with the item ids,
  fingerprints and the Music id cache), the sync use case through the `JobRunner` and the job log
  phases, the M3U writer through `waxlab-fs`, typed events.
- **`waxlab-ui`**: a thin handler and the regenerated contract.
- **Frontend**: the Library sub-tabs, `views/LibraryExport.vue` and `components/export/`
  (destinations list, details, selection tree, options per type), `stores/export.ts`,
  `logic/export.ts` with its spec, i18n (en + pt-BR), help page, e2e.

## Acceptance criteria

- [ ] The Library has the Collection and Export & Sync sub-tabs; Apple Music is offered only on
      macOS.
- [ ] Destinations can be added, edited, duplicated and deleted; two on the same folder are refused.
- [ ] Selection: the whole library and/or all playlists or chosen folders and playlists (never
      neither); a playlist created
      later in a chosen folder goes on the next sync.
- [ ] Pending changes list what changed since the last sync, per playlist, without touching disk.
- [ ] M3U: M3U8/M3U, absolute/relative paths, subfolders/flat, portable unique names, `#EXTINF`.
- [ ] M3U: only changed files are written; a playlist removed from the selection goes to the trash
      only if unchanged since we wrote it; files not ours are never touched without Replace.
- [ ] Apple Music: playlists live in our folder and mirror the selection in order; a re-sync
      updates them; removed ones go; nothing outside our folder changes; no track is deleted.
- [ ] Apple Music: tracks already in Music are linked, not added twice; changed files are refreshed.
- [ ] Each failure case above has a test (fake Music driver, `FaultFs`).
- [ ] Syncs run as jobs with phases in Background tasks, one batch job at a time, with Stop,
      Resume and Retry failed.
- [ ] The destination shows the last sync's details and the history.
- [ ] Preview writes nothing.
- [ ] e2e: an M3U destination with a chosen folder of playlists syncs, re-syncs after a change
      (only that file rewritten) and after a removal (that file in the trash).
