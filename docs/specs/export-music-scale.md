# Apple Music sync at scale, and a clearer screen

Short spec, written before the code and agreed with the user (CLAUDE.md, "Spec first").

## What the user can do

Sync a library of up to millions of tracks to Apple Music, where a sync with little or nothing new
takes about as long as what changed, not as long as the whole library. The Export & Sync screen
says plainly what each option does in Music.

## Behavior

Today every sync asks Music, in batches of 100, whether each known track still exists (10 000 calls
for a million), and a playlist that changed is emptied and filled again in full (one track added
to a 50 000-track playlist sends all 50 000). This changes to:

- **Existence checked where it matters.** A sync no longer asks about every known track. A track
  deleted in Music is still found: Music skips it when a playlist is written, so the playlist then
  lists fewer tracks than were sent. That playlist's tracks are checked, the missing ones added
  again, and the playlist filled once more.
- **A full check now and then.** Once a week, or when the user picks "Check every track" in the
  destination's menu, the sync does today's complete check.
- **Playlists updated by the difference.** The store keeps each written playlist's track list.
  When the new list is the old one with tracks added at the end, only the new tracks are
  appended. Any other change (removed, reordered) empties and fills the playlist as today. A
  count in Music that differs from the store (the user edited it there) also refills it.
- **The whole-library playlist keeps the order tracks joined the library**, so new tracks are
  added at its end and take the fast path above.
- **Changed files** (the "refresh" option) are still found by modification time; reading the
  times of a million local files takes seconds, and nothing is sent to Music for unchanged ones.
- **Screen texts.** For an Apple Music destination, "Whole library" says "Add every track of the
  library to Music"; the playlist with every track is only the toggle below it. M3U keeps
  "One list with every track". Help pages follow. The playlist's name ("Library") stays for now.

Nothing new is written to the user's disk; the store (SQLite, app data) gains the track lists.
No track is ever deleted from the Music library, and only what the destination created is changed.

## Failure cases

Each one becomes a test with the fake `MusicDriver`:

- A track deleted in Music since the last sync: found on the write of a playlist holding it,
  added again, the playlist complete.
- Music refuses the same track again after it was added back: the playlist is written without it
  and the track is reported (no loop).
- Stopped midway, during an append: resume finishes it; the playlist ends complete and with no
  track twice.
- The user edited a playlist in Music (count differs): refilled in full.
- Tracks removed from or reordered in a playlist: refilled in full, never appended twice.
- The weekly full check runs when due and on demand, and not otherwise.
- Music closed or permission revoked midway: same as today (typed error, the sync stops cleanly).
- A store from before this change (no track lists): a playlist with the same paths and count as
  then is left as it is and its list recorded; later syncs diff.

## Layers touched

- `waxlab-export`: no driver change; the pure rule (`diff`: unchanged, append, refill; the joined
  order) lives here. The fake driver counts calls for the tests.
- `waxlab-app` export: existence check per written playlist, full-check schedule, playlist diff,
  library order; store migration for the track lists.
- `waxlab-ui` / contract: `exportSync` gains `fullCheck` (the "Check every track" button; its
  tooltip says it also runs weekly by itself).
- Frontend: export editor texts, menu item, help (en + pt-BR).

## Acceptance criteria

- [x] A sync with no changes makes no existence calls and no appends, only `count` per playlist
      (end to end with the counting fake); the rule decides "unchanged" for 1 000 000 tracks
      (`diff` unit test).
- [x] Adding 1 track to a 50 000-track playlist appends 1 track (`diff`), and end to end one
      added track is the only one sent.
- [x] Every failure case above has a test (`crates/waxlab-app/tests/export.rs`).
- [x] The Apple Music editor texts say what each option does; M3U unchanged.
