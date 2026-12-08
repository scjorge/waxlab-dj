# Backups (one-way folder mirror)

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first"). Once the
feature is merged, its tests are the living spec; this file is not kept up to date. It builds on
Export & Sync (`library-export.md`): destinations, jobs in `tools.db`, Background tasks, one batch
job at a time. A two-way mode (merge both sides, with a last-sync record and conflict copies) is
left for later and is out of scope here.

## What the user can do

In **Export & Sync**, add a destination of type **Backup**: pick one **reference** folder and one
or more **copy** folders (for example the music folder on the computer and two USB drives). A sync
makes each copy an exact mirror of the reference: what is new or changed is copied, and what no
longer exists in the reference is removed from the copy. The reference is never written.

## Screen

- A Backup card in the destinations list, with the usual badges (never synced, up to date, changes
  pending, synced with warnings, failed, running, unavailable). A copy whose drive is unplugged
  shows as **unavailable**; the other copies still sync.
- The detail: the reference, the copies (each with its own state and last sync), **Preview**,
  **Sync now**, **Stop**, the last sync, the history, and the options:
  - **Compare**: size and date (default) / content (byte for byte, slower).
  - **Verify checksum** of each copied file (the transfer engine's option, default on for Backups).
  - **Removed files**: to the trash (default) / **delete permanently** (turning it on shows what it
    means; asked again in the first sync after the change).
- The Explorer's folder menu gets **Back up to…**, which opens the editor with that folder as the
  reference.

## Behavior

1. **Plan** (also what Preview shows, writing nothing): for each copy, the files to **copy** (not
   in the copy), **update** (different by the chosen comparison), **remove** (not in the
   reference), and the folders to remove (empty once their files are gone). Counts and the lists.
2. **Copy and update** go through the transfer engine (`waxlab-transfer`): `.part` file, optional
   SHA-256 read-back, `fsync`, then rename; an update replaces atomically, the old file goes only
   when the new one is complete. Dates are kept.
3. **Removals come last**, per copy, and only when every copy and update of that copy succeeded.
   They go to the trash, or are deleted permanently when that option is on. On a drive without a
   trash (FAT/exFAT USB drives) the trash option moves them to a hidden `.waxlab-backup-removed/`
   folder at the copy's root, which the detail shows with its size and an **Empty** button.
4. The copies are synced one after the other, one phase per copy, in one job.
5. **Ignored on both sides**: `.DS_Store`, `Thumbs.db`, `desktop.ini`, `._*`, our temp files and
   the removed-files folder. Symbolic links are not followed: skipped with a warning.
6. **Names on FAT drives** use the engine's FAT-safe names; the plan matches files by that name, so
   a sanitized file is not copied again on every sync. A file over 4 GiB on FAT fails with why.
7. **Dates**: FAT keeps times in 2-second steps, so dates within 2 s count as equal.
8. **A case-only rename** in the reference (`track.mp3` → `Track.mp3`) is a rename in the copy,
   never a remove plus a copy.

## Safety guards (refused or asked before anything changes)

- **The reference is missing, unreadable or empty**: the sync is refused and nothing is removed (a
  drive not mounted must never look like "everything was deleted").
- **Many removals**: more than 20% of a copy's files or more than 500 files: the sync stops at the
  plan and asks for confirmation with the list.
- **The first sync of a copy** that already has files not in the reference shows them as removals
  and needs explicit confirmation.
- **Refused when saving**: a copy equal to the reference, one inside the other, two copies on the
  same folder, a copy at a drive root or the home folder, and a copy inside another destination.
- **Drives are known by their volume identity** (volume UUID / serial number) plus the path inside
  them, not by mount point or drive letter: a different USB drive at the same `/Volumes/USB` or
  `E:\` is "unavailable", never written.

## Failure cases

Each one becomes a test (use-case tests with `FaultFs`, the transfer engine's fault hook):

- **Disk full or permission denied midway**: files copied so far are complete, the failing one
  leaves no `.part`, no removal happens in that copy; the sync ends failed with the cause; the next
  sync continues.
- **Checksum mismatch**: that file fails, the old version in the copy stays, no removal in that copy.
- **Drive unplugged midway**: the remaining rows fail as not found; nothing else is touched;
  plugged back, the next sync completes it.
- **Cancelled midway**: stops between files; removals not yet done are not done; Resume completes.
- **App or computer stops midway**: the job shows interrupted; Resume re-plans and completes.
- **A file changes in the reference during the sync**: copied as read; the next sync updates it.
- **Each OS**: case-insensitive disks (macOS, Windows), reserved names and invalid characters on
  Windows and FAT, long paths on Windows, the trash on each OS and its absence on FAT drives.

## Layers touched

- **Domain**: the plan, a pure diff of two listings (name matching, FAT names, 2 s dates, case-only
  renames, ignored names, the guards), with unit tests. Lives with the export plan in
  `waxlab-export`.
- **`waxlab-app/src/export/backup.rs`**: the destination kind, listing both sides, the job phases,
  copies through `waxlab-transfer`, removals through `waxlab-fs` (`trash`, `delete_permanently`,
  `move_` to the removed-files folder), typed events.
- **`waxlab-ui`**: handler actions and the regenerated contract.
- **Frontend**: the Backup type in `components/export/` (editor with reference and copies, detail
  per copy, plan preview), `stores/export.ts`, pure logic in `logic/` with a spec, i18n (en +
  pt-BR), the Explorer menu item, help page.

## Acceptance criteria

- [ ] A Backup destination with one reference and several copies can be added, edited and deleted;
      the guards refuse unsafe folders when saving.
- [ ] Preview lists copy / update / remove per copy and writes nothing.
- [ ] A sync makes each copy identical to the reference (by the chosen comparison); the reference
      is never written.
- [ ] Removals happen last and only in a copy whose copies all succeeded; trash by default,
      permanent when chosen, the removed-files folder on drives without a trash.
- [ ] A missing or empty reference removes nothing; many removals and a first sync over existing
      files ask first.
- [ ] A different drive at the same mount point or letter is never written.
- [ ] Each failure case above has a test.
- [ ] Syncs run as jobs in Background tasks with Stop and Resume, one batch job at a time.
- [ ] e2e: a backup to two folders syncs, re-syncs after a file is added, changed and removed in
      the reference (only those change in the copies), and the removed file is in the trash.
