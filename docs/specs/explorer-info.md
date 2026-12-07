# Explorer: file and folder info

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first").

## What the user can do

Right-click a file, a folder or a selection in the Explorer and choose **Info** (also ⌘I on
macOS, Alt+Enter on Windows and Linux) to see what it holds. For a folder, that means its total
size and how many files it holds, as in Finder or Windows Explorer.

## Behavior

- **Info** sits at the end of the context menu, after Rename and Delete. It opens a `WlDialog`
  (`md` width).
- **Every item:** name, kind, location (`WlPathText`), modified date, and read-only status.
- **A file:** its size. An audio file also shows its format, duration, bitrate, sample rate and
  channels, plus its main tags (title, artist, BPM, key), read with the existing tag reader.
- **A folder:** the size is computed in the background and shown as it grows, for example
  "Calculating… 12.4 GB · 3,210 files". When the walk ends, the dialog shows:
  - the total size;
  - the number of files, subfolders and audio files;
  - the space used by each audio format (MP3, FLAC, WAV…), so the user can see what fills a USB
    drive.
- **Several items selected:** one summary, with how many items there are and their total size.
- **Nothing is written to disk.** This is read-only.

## Failure cases

- **Subfolder without permission:** the walk goes on and the total says "3 folders could not be
  read". On macOS, the line also points to Full Disk Access (the same guide as the error dialog).
- **Huge folder, sleeping drive or network share:** progress is updated about every 200 ms. A
  "Stop" button, or closing the dialog, stops the walk at once. The walk does not go through the
  `JobRunner`, so it never blocks or waits on a running tool.
- **Item gone or renamed while the dialog is open:** the dialog shows a clear error, not a crash.
- **Links:**
  - Symbolic links and Windows junctions are not followed: no loops and no double counting.
  - A hard link (the same inode or file index) is counted once.
- **Each OS:** sizes are file lengths, as the size column shows them (not the space allocated on
  disk). Dates are shown in the user's locale.

## Layers touched

- **`waxlab-fs`:** a read-only `walk_size` primitive. It keeps the identity of each file seen
  (inode or file index), never follows links, and stops when cancelled.
- **`waxlab-app`:** the `explorer_info` use case and the typed `ExplorerInfo` and
  `ExplorerInfoProgress` events. A new request cancels the previous walk.
- **`waxlab-ui`:**
  - a thin handler with the `explorerInfo` and `explorerInfoCancel` actions;
  - the regenerated contract.
- **Frontend:**
  - an `ExplorerInfoDialog.vue` built from `WlDialog`, `WlFormGrid` and `WlPathText`;
  - the formatting in `logic/explorerInfo.ts`, with a spec;
  - the menu item and shortcut;
  - i18n in en and pt-BR.

## Acceptance criteria

- [ ] A folder shows its total size and its counts of files, subfolders and audio files, and these
      match a walk generated in the test.
- [ ] Progress events arrive while the walk runs, and Stop or closing the dialog ends it.
- [ ] An unreadable subfolder is counted as unreadable, and the total of the rest is still shown.
- [ ] A symbolic-link loop ends, and a hard link is counted once.
- [ ] An audio file shows its format, duration, bitrate and tags.
- [ ] Several items selected show their combined total.
- [ ] No disk-changing call anywhere in the flow (clippy and `FaultFs` record no writes).
- [ ] The e2e test passes, and the dialog is in `e2e/dialogs.ts` so `layout.spec.ts` checks it.
