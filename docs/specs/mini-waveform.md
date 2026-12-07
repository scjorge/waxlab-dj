# Mini waveform per track

Short spec, written before the code (CLAUDE.md, "Spec first"; redesign plan, phase 5). The user
asked for the redesign to be carried through to the end, which covers agreeing on this file.

## What the user can do

See, on every row of the Collection's track table, a small waveform of the whole track (the
shape of its loudness from start to end), so intros, breaks and drops are visible before playing.

## Behavior

- When the Analyzer analyses a track (the similarity step, which already decodes it to mono
  22 kHz), it also computes a summary of 120 points: the peak of each 1/120 of the track, scaled
  to 0–255 against the loudest point. Pure function, no IO.
- The summary is stored in the library database (`track_waves`, one row per track id, deleted
  with the track). **Nothing is written to the audio files** and no file is opened besides the
  decode the analysis already does.
- The table asks for the waveforms of the rows it shows, in batches by track id
  (`libraryTrackWaves {trackIds}` → `libraryTrackWaves {waves}`), and keeps them in memory for the
  session. Tracks without a summary (never analysed, or analysed before this feature) get none:
  the cell stays empty and nothing else changes. Analysing them again fills it in.

## Failure cases

- Silent track (all zeros): 120 zeros, no division by zero.
- Track shorter than 120 samples, or empty: as many points as there are samples, or none.
- Database write fails: the analysis result is kept and the error logged; the waveform is just
  missing (it is cosmetic).
- Unknown or deleted track ids in the request: left out of the reply.
- The request lists thousands of ids: answered in one query per batch of at most 500.
- OS differences: none (no paths are involved; ids only).

## Layers touched

- `waxlab-app`: `similarity/wave.rs` (pure), `similarity/db/waves.rs` (table), the analyzer, and
  the `track_waves` use case with its event enum.
- `waxlab-ui`: one action in the library handler; the regenerated contract.
- Frontend: `stores/trackWaves.ts` (batching and cache), `WlMiniWave`, the `WlTrackTable` column,
  i18n (en + pt-BR).

## Acceptance criteria

- [ ] `wave_summary` gives 120 points scaled to the peak; silent and short inputs are handled.
- [ ] Saving and reading waveforms round-trips; missing ids are left out; deleting a track deletes
      its waveform.
- [ ] The table shows the waveform for analysed tracks and an empty cell for the others.
- [ ] Scrolling the table with 10 000 rows stays fluid (measured in an e2e test).
