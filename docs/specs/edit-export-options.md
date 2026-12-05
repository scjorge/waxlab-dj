# Edit: full export options

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first").

## What the user can do

When exporting a clip or a mixdown, choose the audio settings as in Audacity or Ableton's export
dialog: format and its encoding, sample rate, bit depth, channels, dither, normalization, what to
render (whole arrangement, loop region, each track separately), and the tags of the file.

## Behavior

One `ExportOptions` panel, shared by the clip export and the mixdown dialogs:

- **Format**: WAV, AIFF, FLAC, MP3, M4A (AAC), OGG Vorbis, Opus.
- **Encoding**, depending on the format:
  - WAV/AIFF: 16-bit, 24-bit or 32-bit float.
  - FLAC: 16 or 24-bit, compression 0–8.
  - MP3: CBR 128–320 kbps, or VBR V0–V9.
  - AAC: 128–320 kbps.
  - Vorbis: quality 0–10.
  - Opus: 64–256 kbps.
- **Sample rate**: the source's rate (the default, the highest among the clips), or 44.1, 48,
  88.2, 96 or 192 kHz. A rate the encoder can't take is fitted (MP3 at 96 kHz becomes 48 kHz), and
  the dialog shows the rate that will actually be used.
- **Channels**: stereo, or mono (a downmix).
- **Dither** when the bit depth goes down (to 16-bit): none or triangular. Triangular is the
  default for 16-bit.
- **Normalize**:
  - off;
  - loudness, to a target LUFS (presets: −14 streaming, −9 club, −23 broadcast) with a true-peak
    ceiling (−2 to 0 dBTP);
  - peak, to a level in dBFS.
- **Render** (mixdown only): the whole arrangement, or the loop region. Then the master, each
  track to its own file, or both. Track files go to a folder named after the export.
- **Tags**: title, artist, album, genre, BPM and key, filled from the project (BPM) or the
  source's tags.
- The last options used are saved in the settings. Long renders show progress and can be
  cancelled.
- Originals are never touched: output goes to new files (the clip export's "overwrite the
  source" stays as it is today).

## Failure cases

Each one becomes a test, with a fake `Transcoder` / `FaultFs`:

- **Disk full or ffmpeg failing midway:** no partial file under the final name. With
  track-by-track renders, the files already finished are kept and reported.
- **Cancelled midway:** the file being written is removed. Files already finished are kept and
  reported.
- **The destination already exists:** never overwritten. A new name is used, e.g.
  "mix (copy).wav". A track folder that exists is merged, file by file.
- **Invalid combinations:**
  - Opus or MP3 at an unsupported rate is fitted.
  - Dither on a lossy or float format is ignored.
  - Mono plus pan is a downmix after the pan.
- **Every OS:** names go through `sanitize_component`, which covers Windows reserved names,
  length and case-only clashes. External drives are handled the same way.

## Layers touched

- `waxlab-media`: `presets.rs` gains the encoder parameters built from the options. It stays the
  only table of formats and encoders.
- `waxlab-app`: `edit/`, one `ExportOptions` for both exports. Renders go through the `JobRunner`,
  with progress and stop, and send typed events.
- `waxlab-ui`: the handlers and the regenerated contract.
- Frontend:
  - `logic/exportOptions.ts`: valid combinations, defaults per format and the summary label, with
    a spec.
  - An `EditExportOptions.vue` component used by both dialogs.
  - Saved options in `stores/`.
  - i18n in en and pt-BR, and a Playwright test of a mixdown export.

## Acceptance criteria

- [ ] Each format and encoding produces a file that ffmpeg reads back with the chosen codec, rate,
      depth and channels (real ffmpeg tests).
- [ ] The source's rate is the default. A rate the encoder can't take is fitted and shown.
- [ ] Loudness normalization reaches the target within ±1 LU, and the true peak stays under the
      ceiling.
- [ ] Track-by-track export writes one file per audible track into a merged folder, overwriting
      nothing.
- [ ] Cancel and failure midway leave no partial file and report what was finished.
- [ ] The options survive a restart.
