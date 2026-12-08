# Edit: project folders kept with the projects

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first").

## What the user can do

The user organizes Edit projects into folders, as today: create, rename and delete a folder, and
move a project into a folder or out of it. From now on, the folders live with the projects in the
app data folder. Clearing that folder also clears the folders, and the folders look the same on
Windows, macOS and Linux.

## Why

Today the folders are kept only in the webview's `localStorage`, under the key
`waxlab_edit_folders_v1` (`components/edit/editProjects.ts`). On macOS, WKWebView ignores the
data folder the app gives it (`Settings::get_folder()/webview`, `waxlab-dj/src/main.rs`). It
writes to `~/Library/WebKit/<app>` instead. As a result:

- deleting the app data folder leaves the folders behind, empty, with no projects in them;
- deleting a project leaves its entry in the folder map.

## Behavior

- **One file.** Folders are stored in `edit_projects/folders.json`, next to the project folders,
  and always written with `waxlab_fs::write_atomic`. The file holds `{ version: 1, folders:
  [{ id, name }], projects: { <projectId>: <folderId> } }`.
- **Not in `index.db`.** That database is a cache that `Projects::list` rebuilds from the project
  folders. Deleting it must never lose the folders.
- **The list carries the folders.** The `editProjectsList` event gains `folders:
  Vec<EditProjectFolder>`, and each `EditProjectSummary` gains `folderId: Option<String>`. Every
  folder action answers with this list, so the screen always shows what is on disk.
- **The list cleans up the map.** When the projects are listed, an entry is dropped from
  `projects` if its project folder is gone or its folder id no longer exists. The file is
  rewritten only when something actually changed.
- **New actions** in the Edit handler:
  - `editFolderCreate {name}`: creates a folder with a new id.
  - `editFolderRename {id, name}`: renames a folder.
  - `editFolderDelete {id}`: removes the folder, and its projects go back to "No folder". This
    never deletes a project.
  - `editProjectMoveToFolder {projectId, folderId | null}`: `null` means "No folder".
- **Names.** A name is trimmed, must not be empty and has at most 100 characters. Two folders may
  share a name, because the id tells them apart. A name is a label only: no real folder is
  created on disk.
- **Deleting a project** (`editDeleteProject`) also removes it from the map.
- **One-time migration from `localStorage`.**
  - On start, if `waxlab_edit_folders_v1` exists, the frontend sends it once with
    `editFoldersImportLegacy {folders, projects}`.
  - The backend imports it only if `folders.json` does not exist yet **and** at least one project
    exists. Entries pointing to projects that do not exist are dropped.
  - With no projects (a fresh data folder, as in the reported case), nothing is imported.
  - Either way, once the backend answers, the frontend removes the key, so the import never runs
    twice.

## Failure cases

Each one becomes a use-case test with `FaultFs`:

- **Disk full or permission denied while saving.** `folders.json` is left as it was (atomic
  write), and the user sees a typed error mapped to an i18n key. The screen goes back to the state
  on disk, and no change shows as made when it was not.
- **Power loss midway through a save.** Either the old file or the new one is complete. A
  temporary file left behind is hidden, recognizable (`is_safe_rewrite_temp`) and cleaned up.
- **`folders.json` corrupt or from a newer version.**
  - It is never overwritten silently: it is kept aside as `folders.json.bak-<timestamp>`.
  - The app shows the projects without folders and logs a warning (no personal paths above
    `debug`).
  - The next folder action starts a new file.
- **Unknown or invalid ids.** Renaming or deleting a folder that does not exist, or moving a
  project that does not exist, changes nothing and answers with the current list. A project id
  goes through the same check as `Projects::dir` (no path separators, never `..`).
- **A project folder copied in by hand** (it has no map entry) shows under "No folder".
- **Two windows or quick clicks.** The backend runs the actions one after another. Each action
  reads the file, changes it and writes it back, and the last answer is the true state.
- **Windows / macOS / Linux.** The file is in the same data folder on all three systems. Ids are
  generated, so case-insensitive disks or reserved names cannot affect them. Names are never used
  as paths.
- **Cancel.** Each action is short (one small file), so there is nothing to cancel and no
  `JobRunner` is involved.

## Layers touched

- **`waxlab-app`:**
  - a new `edit/folders.rs` module, which reads, writes and cleans up `folders.json` through
    `waxlab-fs`;
  - in `edit/projects.rs`, `list` and `delete` call into it;
  - the `EditProjectFolder` type, and the new fields in `EditProjectSummary` and
    `editProjectsList`.
- **`waxlab-ui`:**
  - the new actions in `handlers/edit.rs`, typed with ts-rs;
  - the regenerated `protocol.ts`.
- **Frontend:**
  - `editProjects.ts` takes its folders and map from the server and sends the actions. It no
    longer writes the folders to `localStorage` (the projects view mode stays there, since it is
    an interface preference);
  - the migration decision lives in the backend; the frontend only sends the old key once and
    removes it;
  - i18n for the new errors, in en and pt-BR.

## Out of scope

The other interface preferences kept in `localStorage` (column widths, panels, player options)
still stay in the webview's storage on macOS. Moving the webview data into the app data folder
on macOS would be a separate change, with its own ADR.

## Acceptance criteria

- [ ] Create, rename and delete a folder, and move a project into and out of a folder: each one
      is written to `folders.json` and comes back in `editProjectsList`.
- [ ] Deleting a folder keeps its projects, which then show under "No folder".
- [ ] Deleting a project removes its map entry; a project folder deleted by hand is dropped from
      the map on the next list.
- [ ] Deleting `index.db` keeps the folders.
- [ ] A fresh data folder with an old `localStorage` key shows no folders, and the key is
      removed.
- [ ] An existing install with projects keeps its folders after the update (migration), and
      entries for missing projects are dropped.
- [ ] Disk full or a power loss during a save (`FaultFs`) leaves the old `folders.json` intact and
      shows a translated error.
- [ ] A corrupt `folders.json` is kept as a `.bak-*` file and never overwritten silently.
- [ ] e2e: create a folder, move a project into it, reload the app (with the webview storage
      cleared), and the folder and the project are still there.
