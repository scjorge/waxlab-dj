# Edit: join clips

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first").

## What the user can do

Select two or more clips on the same track and join them into one clip, as in Audacity or Waveform.
The space between clips that are apart stays as silence inside the new clip. The action is
"Join clips" in the toolbar (next to Split), with the shortcut Ctrl/Cmd+J; the timeline has no clip
context menu. One undo brings the original clips back.

## Behavior

- The selected clips are grouped by track. Each track with two or more selected clips becomes one
  clip. A track with a single selected clip is left alone. The action is off when no track has two.
- **Pieces of the same file, side by side** (the usual case after a split): the clips share the
  file, the timeline and the source time without a gap, and have the same sound settings (gain,
  effects, tempo, key) and no fades at the joints. They become one clip again with no rendering
  and nothing written to disk.
- **Anything else** (different files, gaps, different settings): the clips are rendered into a new
  audio file with the mixdown engine, from the start of the first clip to the end of the last.
  Gaps are silence; overlapping clips are mixed.
  - The file is WAV 32-bit float, at the highest sample rate among the clips, so nothing is lost.
  - It goes to the project's `audio/` folder, or to `Music/waxlab/edits` for an unsaved project.
    It is named `<first clip name> (joined).wav`, and a taken name gets a free one.
  - If every clip has the same sound settings, they are rendered dry and the new clip keeps them,
    so the effects stay editable. Otherwise each clip's settings are baked into the file and the
    new clip starts neutral.
  - The first clip's fade-in and the last clip's fade-out stay as fades of the new clip. Fades
    between clips are baked.
  - Track volume, pan, mute and solo are not baked: they still belong to the track.
- The new clip takes the first clip's name (with "(joined)") and color, and stays selected.
- Undo restores the original clips. A file already rendered stays on disk and the source files are
  never touched.

## Failure cases

- **Disk full, permission denied or ffmpeg failing midway:** the timeline is unchanged, no partial
  file remains under the final name (the render engine writes to a hidden temp file first), and
  an error says why.
- **Cancelled midway** (the render shows progress and can be stopped like an export): the
  timeline is unchanged and the partial file is removed.
- **A source file is missing:** nothing is rendered, the timeline is unchanged, and the error names
  the file.
- **The destination name is taken:** never overwritten; a free name is used, e.g.
  "Song (joined) (copy).wav".
- **Every OS:** the name goes through `sanitize_component`, which covers Windows reserved names,
  length and case-only clashes.

## Layers touched

- `waxlab-app` `edit`: a "join" render built on the mixdown (one track, a range, a fixed lossless
  format, dry or baked), through the `JobRunner`, with its done event.
- `waxlab-ui`: handler and regenerated contract.
- Frontend:
  - `logic/editJoin.ts` (with a spec): grouping by track, the "same file, side by side" check, and
    building the new clip;
  - the action in the clip menu, the toolbar and the keys, and its help line;
  - i18n texts in en and pt-BR.

## Acceptance criteria

- [ ] Two halves of a split, unchanged, join back into the original clip with nothing written.
- [ ] Two clips with a 2 s gap become one clip whose audio has 2 s of silence at that spot.
- [ ] Clips with different effects are baked; clips with the same effects keep them on the new clip.
- [ ] Only clips on the same track are joined; each track is joined separately.
- [ ] One undo restores the original clips.
- [ ] ffmpeg failing, cancelling or a missing source leaves the timeline as it was, with no partial file.
- [ ] A taken name is never overwritten.
