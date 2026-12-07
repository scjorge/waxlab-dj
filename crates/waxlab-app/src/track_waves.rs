//! The tracks' mini waveforms for the track table (spec mini-waveform.md): the summaries the
//! Analyzer stored, asked for by track id.

use serde::Serialize;

use crate::similarity::db::with_db;

/// The waveform summary of one track: 0–255 peaks from start to end
#[derive(Debug, Clone, PartialEq, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackWave {
    pub track_id: String,
    pub peaks: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum TrackWavesEvent {
    /// The waveforms of the asked tracks that have one (the others are left out)
    LibraryTrackWaves { waves: Vec<TrackWave> },
}
crate::event_value!(TrackWavesEvent);

/// `libraryTrackWaves {waves}` for `track_ids`. A database error answers no waveforms (they are
/// cosmetic) and is logged.
pub fn track_waves(track_ids: Vec<String>) -> TrackWavesEvent {
    let waves = with_db(|db| db.track_waves(&track_ids))
        .map_err(|e| log::warn!("Reading the waveform summaries failed: {e}"))
        .unwrap_or_default()
        .into_iter()
        .map(|(track_id, peaks)| TrackWave { track_id, peaks })
        .collect();
    TrackWavesEvent::LibraryTrackWaves { waves }
}
