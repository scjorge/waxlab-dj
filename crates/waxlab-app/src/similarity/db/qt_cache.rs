//! The Quick Tag cache: parsed tracks keyed by path, mtime and size.

use super::*;

impl SimilarityDb {
    pub fn qt_cache_get(&self, path: &str, mtime_sec: i64, file_size: u64) -> Option<String> {
        if mtime_sec == 0 || file_size == 0 {
            return None;
        }
        let mut stmt = self
            .conn
            .prepare_cached("SELECT mtime_sec, file_size, track_json FROM qt_cache WHERE path = ?1 LIMIT 1")
            .ok()?;
        let row: Option<(i64, i64, String)> = stmt
            .query_row(params![path], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .optional()
            .ok()
            .flatten();
        match row {
            Some((m, s, json)) if m == mtime_sec && s as u64 == file_size => Some(json),
            _ => None,
        }
    }

    pub fn qt_cache_put_many(&mut self, entries: &[(String, i64, u64, String)]) {
        if entries.is_empty() {
            return;
        }
        if let Ok(tx) = self.conn.transaction() {
            if let Ok(mut stmt) = tx.prepare_cached(
                "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
            ) {
                for (p, m, s, j) in entries {
                    let _ = stmt.execute(params![p, m, *s as i64, j]);
                }
            }
            let _ = tx.commit();
        }
    }

    /// Instant read of already-cached QuickTag JSONs under `folder_path` before walking disk,
    /// pruning entries whose files no longer exist on disk (e.g. moved/deleted in Finder).
    pub fn qt_cache_list_by_folder(
        &mut self,
        folder_path: &str,
        recursive: bool,
        max_items: Option<usize>,
    ) -> Vec<(String, String)> {
        let mut prefix = folder_path.to_string();
        if !prefix.ends_with('/') && !prefix.ends_with('\\') {
            prefix.push(std::path::MAIN_SEPARATOR);
        }
        let prefix_len = prefix.chars().count() as i64;
        let folder = Path::new(folder_path);

        let rows_vec: Vec<(String, String)> = {
            let Ok(mut stmt) = self.conn.prepare_cached(
                "SELECT path, track_json FROM qt_cache WHERE substr(path, 1, ?1) = ?2 ORDER BY path ASC",
            ) else {
                return Vec::new();
            };
            let Ok(rows) = stmt.query_map(params![prefix_len, prefix], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            }) else {
                return Vec::new();
            };
            rows.flatten().collect()
        };

        let cap = max_items.unwrap_or(usize::MAX);
        let mut out = Vec::new();
        let mut stale = Vec::new();
        for (p, json) in rows_vec {
            if !recursive && Path::new(&p).parent() != Some(folder) {
                continue;
            }
            if !Path::new(&p).exists() {
                stale.push(p);
                continue;
            }
            out.push((p, json));
            if out.len() >= cap {
                break;
            }
        }
        if !stale.is_empty() {
            if let Ok(tx) = self.conn.transaction() {
                for p in &stale {
                    let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![p]);
                }
                let _ = tx.commit();
            }
        }
        out
    }

    /// Bulk-fetch already-cached QuickTag JSONs matching a set of paths without touching disk.
    pub fn qt_cache_list_by_paths(&self, wanted: &std::collections::HashSet<String>) -> Vec<(String, String)> {
        if wanted.is_empty() {
            return Vec::new();
        }
        let Ok(mut stmt) = self.conn.prepare_cached("SELECT path, track_json FROM qt_cache") else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for row in rows.flatten() {
            if wanted.contains(&row.0) {
                out.push(row);
            }
        }
        out
    }
}
