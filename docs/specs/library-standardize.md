# Library standardize

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first"). Once the
feature is merged, its tests are the living spec; this file is not kept up to date. It builds on
background tools (`background-tools.md`, ADR 002): tool jobs in `tools.db`, the Background tasks
panel, Resume and one batch tool at a time.

## What the user can do

In the Library tab, open **Standardize**, keep **standardize profiles** and run one on the whole
library or on one folder of it. A profile chains the batch tools, each with one of its own
profiles, in a fixed order. The run goes on in the background with the progress of each phase
(tool) and, inside each phase, its file-by-file log.

## Behavior

- **Profiles** (create, duplicate, rename, delete), kept in the settings like the tools' profiles.
  A profile has one step per tool, each on or off, with at least one on:

  | Order | Tool | Its setting |
  |---|---|---|
  | 1 | Repair | Fix (no profiles: the tool has none) |
  | 2 | Auto Tag | an Auto Tag profile |
  | 3 | Analyzer | an Analyzer profile |
  | 4 | Renamer | a Renamer profile |
  | 5 | Converter | a Converter profile |
  | 6 | Loudness | a Loudness profile |

  **The order is fixed**: it can't be changed. Fix files first, then tags, then the values read
  from the audio, then names (from the right tags), then the format, and loudness last (its gain
  goes on the final file).
- **Scope**: the whole library (every root) or one folder chosen inside the library roots.
- **Simulate** runs the steps that have a dry run (Repair scan, Renamer preview, Analyzer and
  Loudness dry run) and shows what each phase would do. Converter and Auto Tag show only how many
  files they would get. Nothing is written.
- **Start** first lists the steps that change files (move, convert, send originals to the trash)
  in a confirmation, stronger for the whole library. Then:
  - phase 0, **Listing**: a snapshot of the scope's files (the formats of `FORMATS`);
  - each step runs on the **output list of the step before**, never on a new scan of the folder.
    A renamed file goes on under its new name; a converted file goes on as the converted file,
    even when the Converter keeps the original (the original is left as it was);
  - **a file that fails or is not found in a step leaves the run**: the later steps don't touch it;
  - the tool profiles are **copied into the job at Start**. Editing or deleting a tool profile
    later does not change a running or resumed run. A profile that points to a deleted tool profile
    can't start until it is fixed.
- **One job in Background tasks**: the standardize job, with one child job per phase (the normal
  tool job with its log). The pill shows "Standardize · phase 3/5 · Renamer 41% · current file";
  the panel shows the phases as steps (done, running, waiting, with their counts) and each phase
  opens its log. The end summary says how many files went through every step and how many stopped,
  and at which step.
- **It holds the batch slot from Start to end, between phases too**: no other batch tool can start
  in either tab ("Standardize running (phase 3/5)"), and no second standardize run.
- **Stop** ends the current phase as the tool's Stop does; the job is stopped. **Resume** continues
  from that phase: finished phases are not done again, and in the phase the files already logged
  are skipped (the Resume of `background-tools.md`).
- Files are written by each tool exactly as today: atomic writes, nothing overwritten unless asked,
  moves across drives copy, verify, then delete. The library database follows the new paths
  (`file_moved`) and the new tags as each file finishes.

## Failure cases

Each one becomes a test (use-case test with `FaultFs` / a fake `Transcoder` / a fake tagger):

- **App closed or crash in phase 3:** the job is interrupted; Resume finishes phase 3 without
  redoing its finished files, then runs phases 4 to 6. Phases 1–2 are not run again.
- **Disk full or permission denied on a file in the Converter:** that file fails (the original is
  intact) and leaves the run; the other files go on to Loudness.
- **Cancelled midway:** the file in progress is rolled back by its tool; the files done stay done;
  the job is stopped and can be resumed.
- **A file disappears between phases** (moved by hand, drive unplugged): "not found" in the next
  phase, and it leaves the run; nothing is written at the old path.
- **The destination already exists** (Renamer, Converter): the tool profile's conflict policy
  (Skip / Replace / KeepBoth) decides, as today.
- **A tool profile was deleted:** the standardize profile shows which step is broken; Start is
  refused with that message.
- **Auto Tag without platforms or without network:** Start is refused when no platform is set;
  network failures are per-file failures (the file leaves the run).
- **Another batch tool or a standardize run is already running:** Start is refused with a typed
  error, shown translated.
- **The library folder is gone** (drive unplugged) at Listing: the run ends with a clear message
  and no phase starts.
- **Windows / macOS / Linux:** paths carried between phases keep their exact form; a case-only
  rename on a case-insensitive disk is followed by the next phases.

## Layers touched

- `waxlab-app`: `standardize.rs` use case (Listing, then each tool's run on the list handed on, the
  stop and resume of the whole run), typed events; `tooljobs`: `parent_id` and `phase` on
  `tool_jobs`, the standardize job kind; each tool's run gives back its output list.
- `waxlab-ui`: `handlers/standardize.rs` and the regenerated contract.
- Frontend: `stores/standardize.ts`, `logic/standardize.ts` (profile validation, resolving tool
  profiles into the configs sent at Start) with its spec, `components/standardize/` (profile list,
  step editor, scope picker, simulate result, confirmation), the phases view in the Background
  tasks panel, i18n (en + pt-BR), help page.

## Acceptance criteria

- [ ] The Library tab opens Standardize; profiles can be created, duplicated, renamed and deleted,
      with at least one step on, and the order of the steps can't be changed.
- [ ] Scope: the whole library or one folder inside the library roots.
- [ ] Simulate writes nothing and shows what each phase would do.
- [ ] Start shows the steps that change files and runs the phases in the fixed order, each on the
      output list of the one before (renamed and converted files are followed).
- [ ] A file that fails or is missing in a step is not touched by the later steps; the summary
      says where each stopped.
- [ ] The tool profiles are copied at Start: editing them during the run changes nothing.
- [ ] Background tasks shows the standardize job with its phases and each phase's log; the pill
      shows the phase and its progress, on every screen.
- [ ] While it runs, every other batch tool is refused in both tabs, also between phases.
- [ ] Stop, then Resume, finishes the run without redoing finished phases or finished files.
- [ ] Killed in a phase: every file is intact or complete, and Resume finishes the run.
- [ ] The library database follows renamed and converted paths.
- [ ] An e2e test runs a profile (Repair, Renamer, Converter, Loudness) on a folder of generated
      files, follows the phases in the panel and checks the files on disk.
- [ ] CI is green on Windows, macOS and Linux.
