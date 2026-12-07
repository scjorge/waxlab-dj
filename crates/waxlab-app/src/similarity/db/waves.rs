//! The tracks' mini waveforms (spec mini-waveform.md), one row per track id, deleted with it.

use super::*;

/// Ids asked for in one query
const BATCH: usize = 500;

impl SimilarityDb {
    /// Store (or replace) the waveform summary of `track_id`
    pub fn save_track_wave(&self, track_id: &str, peaks: &[u8]) -> Result<(), Error> {
        self.conn.execute(
            "INSERT INTO track_waves (track_id, peaks) VALUES (?1, ?2)
             ON CONFLICT(track_id) DO UPDATE SET peaks = excluded.peaks",
            params![track_id, peaks],
        )?;
        Ok(())
    }

    /// Compute and store the waveform summary of `track_id` from its decoded samples. Cosmetic, so a
    /// failed write only logs (the analysis goes on)
    pub fn save_wave_of(&self, track_id: &str, samples: &[f32]) {
        let wave = crate::similarity::wave::wave_summary(samples, crate::similarity::wave::WAVE_POINTS);
        if let Err(e) = self.save_track_wave(track_id, &wave) {
            log::warn!("Saving the waveform summary failed: {e}");
        }
    }

    /// The waveforms of the `track_ids` that have one; the others are left out
    pub fn track_waves(&self, track_ids: &[String]) -> Result<Vec<(String, Vec<u8>)>, Error> {
        let mut out = Vec::new();
        for chunk in track_ids.chunks(BATCH) {
            let marks = vec!["?"; chunk.len()].join(",");
            let mut stmt = self.conn.prepare(&format!(
                "SELECT track_id, peaks FROM track_waves WHERE track_id IN ({marks})"
            ))?;
            let rows = stmt.query_map(rusqlite::params_from_iter(chunk.iter()), |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
            })?;
            for row in rows {
                out.push(row?);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> (SimilarityDb, PathBuf) {
        let tmp = std::env::temp_dir().join(format!("waxlab_waves_test_{}", Uuid::new_v4()));
        let db = open_test_db(&tmp);
        db.conn
            .execute(
                "INSERT INTO tracks (track_id, created_at, updated_at) VALUES ('t1', 0, 0), ('t2', 0, 0)",
                [],
            )
            .unwrap();
        (db, tmp)
    }

    #[test]
    fn waves_round_trip_and_unknown_ids_are_left_out() {
        let (db, tmp) = db();
        db.save_track_wave("t1", &[1, 2, 3]).unwrap();
        db.save_track_wave("t1", &[4, 5]).unwrap();
        let got = db.track_waves(&["t1".into(), "t2".into(), "nope".into()]).unwrap();
        assert_eq!(got, vec![("t1".to_string(), vec![4, 5])]);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn deleting_a_track_deletes_its_wave() {
        let (db, tmp) = db();
        db.save_track_wave("t2", &[9]).unwrap();
        db.conn.execute("DELETE FROM tracks WHERE track_id = 't2'", []).unwrap();
        assert!(db.track_waves(&["t2".into()]).unwrap().is_empty());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn more_ids_than_a_batch_are_answered() {
        let (db, tmp) = db();
        db.save_track_wave("t1", &[7]).unwrap();
        let mut ids: Vec<String> = (0..1200).map(|i| format!("x{i}")).collect();
        ids.push("t1".into());
        assert_eq!(db.track_waves(&ids).unwrap().len(), 1);
        let _ = fs::remove_dir_all(&tmp);
    }
}
