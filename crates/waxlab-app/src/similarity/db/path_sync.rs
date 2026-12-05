//! Path changes made by the Explorer and transfers (moved, copied, deleted) and library roots on
//! drives that mount at a different path.

use super::*;

impl SimilarityDb {
    fn rewrite_qt_json_path(track_json: &str, new_path: &str) -> String {
        if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(track_json) {
            if let Some(obj) = v.as_object_mut() {
                obj.insert("path".to_string(), serde_json::Value::String(new_path.to_string()));
                if let Some(fname) = Path::new(new_path).file_name().and_then(|s| s.to_str()) {
                    obj.insert("filename".to_string(), serde_json::Value::String(fname.to_string()));
                }
            }
            if let Ok(s) = serde_json::to_string(&v) {
                return s;
            }
        }
        track_json.to_string()
    }

    fn dir_prefix(p: &str) -> String {
        let mut s = p.to_string();
        if !s.ends_with('/') && !s.ends_with('\\') {
            s.push(std::path::MAIN_SEPARATOR);
        }
        s
    }

    /// Sync SQLite (`audio_files` & `qt_cache`) after files or folders are moved/renamed.
    pub fn sync_paths_moved(&mut self, pairs: &[(String, String)]) -> usize {
        if pairs.is_empty() {
            return 0;
        }
        let now = now_ts();
        let decomposed: Vec<(String, String, (String, String), (String, String))> = pairs
            .iter()
            .filter(|(o, n)| o != n)
            .map(|(o, n)| {
                let old_rr = self.decompose_readonly(Path::new(o));
                let new_rr = self.decompose_and_register(Path::new(n));
                (o.clone(), n.clone(), old_rr, new_rr)
            })
            .collect();
        if decomposed.is_empty() {
            return 0;
        }

        let mut affected = 0usize;
        let Ok(tx) = self.conn.transaction() else {
            return 0;
        };

        for (old_path, new_path, (old_root, old_rel), (new_root, new_rel)) in &decomposed {
            let old_prefix = Self::dir_prefix(old_path);
            let new_prefix = Self::dir_prefix(new_path);
            let old_prefix_len = old_prefix.chars().count() as i64;

            // 1. Update audio_files (exact + children if directory)
            let mut audio_updates: Vec<(String, String, String, String)> =
                vec![(old_root.clone(), old_rel.clone(), new_root.clone(), new_rel.clone())];
            if old_rel.is_empty() {
                if let Ok(mut stmt) = tx.prepare_cached("SELECT rel_path FROM audio_files WHERE root_id = ?1") {
                    if let Ok(rows) = stmt.query_map(params![old_root], |r| r.get::<_, String>(0)) {
                        for child_rel in rows.flatten() {
                            if !child_rel.is_empty() {
                                let dst_rel = if new_rel.is_empty() {
                                    child_rel.clone()
                                } else {
                                    format!("{new_rel}/{child_rel}")
                                };
                                audio_updates.push((old_root.clone(), child_rel, new_root.clone(), dst_rel));
                            }
                        }
                    }
                }
            } else {
                let rel_prefix = format!("{old_rel}/");
                let rel_prefix_len = rel_prefix.chars().count() as i64;
                if let Ok(mut stmt) = tx.prepare_cached(
                    "SELECT rel_path FROM audio_files WHERE root_id = ?1 AND substr(rel_path, 1, ?2) = ?3",
                ) {
                    if let Ok(rows) = stmt.query_map(params![old_root, rel_prefix_len, &rel_prefix], |r| {
                        r.get::<_, String>(0)
                    }) {
                        for child_rel in rows.flatten() {
                            if let Some(sub) = child_rel.strip_prefix(&rel_prefix) {
                                let dst_rel = if new_rel.is_empty() {
                                    sub.to_string()
                                } else {
                                    format!("{new_rel}/{sub}")
                                };
                                audio_updates.push((old_root.clone(), child_rel, new_root.clone(), dst_rel));
                            }
                        }
                    }
                }
            }

            for (s_root, s_rel, d_root, d_rel) in audio_updates {
                let _ = tx.execute(
                    "DELETE FROM audio_files WHERE root_id = ?1 AND rel_path = ?2 AND NOT (root_id = ?3 AND rel_path = ?4)",
                    params![&d_root, &d_rel, &s_root, &s_rel],
                );
                let fname = Path::new(&d_rel).file_name().and_then(|s| s.to_str()).unwrap_or("");
                if let Ok(n) = tx.execute(
                    "UPDATE audio_files SET root_id = ?3, rel_path = ?4, filename = ?5, availability_status = 'available', last_verified_at = ?6 WHERE root_id = ?1 AND rel_path = ?2",
                    params![&s_root, &s_rel, &d_root, &d_rel, fname, now],
                ) {
                    affected += n;
                }
            }

            // 1b. Playlist entries follow the file (exact + children if directory). Done
            // separately from audio_files because playlists may hold files outside the library.
            {
                let mut pl_updates: Vec<(String, String)> = Vec::new();
                // Whole root moved (old_rel empty): every entry of that root matches
                let sql = "SELECT DISTINCT rel_path FROM playlist_items WHERE root_id = ?1
                           AND (?2 = '' OR rel_path = ?2 OR substr(rel_path, 1, ?3) = ?2 || '/')";
                let child_len = old_rel.chars().count() as i64 + 1;
                if let Ok(mut stmt) = tx.prepare_cached(sql) {
                    if let Ok(rows) = stmt.query_map(params![old_root, old_rel, child_len], |r| r.get::<_, String>(0)) {
                        for rel in rows.flatten() {
                            let dst_rel = if rel == *old_rel {
                                new_rel.clone()
                            } else {
                                let sub = if old_rel.is_empty() {
                                    rel.as_str()
                                } else {
                                    &rel[old_rel.len() + 1..]
                                };
                                if new_rel.is_empty() {
                                    sub.to_string()
                                } else {
                                    format!("{new_rel}/{sub}")
                                }
                            };
                            pl_updates.push((rel, dst_rel));
                        }
                    }
                }
                for (s_rel, d_rel) in pl_updates {
                    let fname = Path::new(&d_rel).file_name().and_then(|s| s.to_str()).unwrap_or("");
                    let _ = tx.execute(
                        "UPDATE playlist_items SET root_id = ?3, rel_path = ?4, filename = ?5 WHERE root_id = ?1 AND rel_path = ?2",
                        params![old_root, &s_rel, new_root, &d_rel, fname],
                    );
                }
            }

            // 2. Update qt_cache (exact + children if directory)
            let mut qt_rows: Vec<(String, i64, i64, String)> = Vec::new();
            if let Ok(mut stmt) = tx.prepare_cached(
                "SELECT path, mtime_sec, file_size, track_json FROM qt_cache WHERE path = ?1 OR substr(path, 1, ?2) = ?3",
            ) {
                if let Ok(rows) = stmt.query_map(params![old_path, old_prefix_len, old_prefix], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                }) {
                    qt_rows.extend(rows.flatten());
                }
            }
            for (src, mtime, fsize, json) in qt_rows {
                let dst = if src == *old_path {
                    new_path.clone()
                } else if let Some(rel) = src.strip_prefix(&old_prefix) {
                    format!("{new_prefix}{rel}")
                } else {
                    continue;
                };
                let updated_json = Self::rewrite_qt_json_path(&json, &dst);
                let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![src]);
                let _ = tx.execute(
                    "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
                    params![dst, mtime, fsize, updated_json],
                );
            }
        }

        let _ = tx.commit();
        affected
    }

    /// Sync SQLite (`audio_files` & `qt_cache`) after files or folders are copied/duplicated.
    pub fn sync_paths_copied(&mut self, pairs: &[(String, String)]) -> usize {
        if pairs.is_empty() {
            return 0;
        }
        let now = now_ts();
        let decomposed: Vec<(String, String, (String, String), (String, String))> = pairs
            .iter()
            .filter(|(s, d)| s != d)
            .map(|(s, d)| {
                let src_rr = self.decompose_readonly(Path::new(s));
                let dst_rr = self.decompose_and_register(Path::new(d));
                (s.clone(), d.clone(), src_rr, dst_rr)
            })
            .collect();
        if decomposed.is_empty() {
            return 0;
        }

        let mut affected = 0usize;
        let Ok(tx) = self.conn.transaction() else {
            return 0;
        };

        for (src_path, dst_path, (src_root, src_rel), (dst_root, dst_rel)) in &decomposed {
            let src_prefix = Self::dir_prefix(src_path);
            let dst_prefix = Self::dir_prefix(dst_path);
            let src_prefix_len = src_prefix.chars().count() as i64;

            // 1. Clone audio_files rows pointing to the same track_id
            let rel_prefix = format!("{src_rel}/");
            let rel_prefix_len = rel_prefix.chars().count() as i64;
            let mut audio_rows: Vec<(String, String, String, i64, i64, f64, String, String, String, String)> =
                Vec::new();
            let query = if src_rel.is_empty() {
                "SELECT rel_path, track_id, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint
                 FROM audio_files WHERE root_id = ?1"
            } else {
                "SELECT rel_path, track_id, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint
                 FROM audio_files WHERE root_id = ?1 AND (rel_path = ?2 OR substr(rel_path, 1, ?3) = ?4)"
            };
            if let Ok(mut stmt) = tx.prepare_cached(query) {
                let mapper = |r: &rusqlite::Row| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                    ))
                };
                let rows_res = if src_rel.is_empty() {
                    stmt.query_map(params![src_root], mapper)
                } else {
                    stmt.query_map(params![src_root, src_rel, rel_prefix_len, &rel_prefix], mapper)
                };
                if let Ok(rows) = rows_res {
                    audio_rows.extend(rows.flatten());
                }
            }
            for (s_rel, track_id, ext, fsize, mtime, dur, fhash, fasthash, dechash, fp) in audio_rows {
                let d_rel = if s_rel == *src_rel {
                    dst_rel.clone()
                } else if src_rel.is_empty() {
                    if dst_rel.is_empty() {
                        s_rel.clone()
                    } else {
                        format!("{dst_rel}/{s_rel}")
                    }
                } else if let Some(sub) = s_rel.strip_prefix(&rel_prefix) {
                    if dst_rel.is_empty() {
                        sub.to_string()
                    } else {
                        format!("{dst_rel}/{sub}")
                    }
                } else {
                    continue;
                };
                let fname = Path::new(&d_rel)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let new_fid = Uuid::new_v4().to_string();
                if let Ok(n) = tx.execute(
                    "INSERT INTO audio_files (file_id, track_id, root_id, rel_path, filename, extension, file_size, mtime_sec, duration_sec, file_hash, fast_hash, decoded_audio_hash, acoustic_fingerprint, availability_status, last_verified_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'available', ?14)
                     ON CONFLICT(root_id, rel_path) DO UPDATE SET track_id = excluded.track_id, filename = excluded.filename, last_verified_at = excluded.last_verified_at",
                    params![new_fid, track_id, dst_root, d_rel, fname, ext, fsize, mtime, dur, fhash, fasthash, dechash, fp, now],
                ) {
                    affected += n;
                }
            }

            // 2. Clone qt_cache rows
            let mut qt_rows: Vec<(String, i64, i64, String)> = Vec::new();
            if let Ok(mut stmt) = tx.prepare_cached(
                "SELECT path, mtime_sec, file_size, track_json FROM qt_cache WHERE path = ?1 OR substr(path, 1, ?2) = ?3",
            ) {
                if let Ok(rows) = stmt.query_map(params![src_path, src_prefix_len, src_prefix], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                }) {
                    qt_rows.extend(rows.flatten());
                }
            }
            for (s_path, mtime, fsize, json) in qt_rows {
                let d_path = if s_path == *src_path {
                    dst_path.clone()
                } else if let Some(rel) = s_path.strip_prefix(&src_prefix) {
                    format!("{dst_prefix}{rel}")
                } else {
                    continue;
                };
                let updated_json = Self::rewrite_qt_json_path(&json, &d_path);
                let _ = tx.execute(
                    "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
                    params![d_path, mtime, fsize, updated_json],
                );
            }
        }

        let _ = tx.commit();
        affected
    }

    /// Sync SQLite (`audio_files`, `qt_cache`, orphan `tracks`) after files or folders are deleted.
    pub fn sync_paths_deleted(&mut self, paths: &[String]) -> usize {
        if paths.is_empty() {
            return 0;
        }
        let decomposed: Vec<(String, String, String)> = paths
            .iter()
            .map(|p| {
                let (rid, rel) = self.decompose_readonly(Path::new(p));
                (p.clone(), rid, rel)
            })
            .collect();

        let mut affected = 0usize;
        let Ok(tx) = self.conn.transaction() else {
            return 0;
        };

        for (p, rid, rel) in &decomposed {
            let prefix = Self::dir_prefix(p);
            let prefix_len = prefix.chars().count() as i64;
            let _ = tx.execute(
                "DELETE FROM qt_cache WHERE path = ?1 OR substr(path, 1, ?2) = ?3",
                params![p, prefix_len, prefix],
            );
            let res = if rel.is_empty() {
                tx.execute("DELETE FROM audio_files WHERE root_id = ?1", params![rid])
            } else {
                let rel_prefix = format!("{rel}/");
                let rel_prefix_len = rel_prefix.chars().count() as i64;
                tx.execute(
                    "DELETE FROM audio_files WHERE root_id = ?1 AND (rel_path = ?2 OR substr(rel_path, 1, ?3) = ?4)",
                    params![rid, rel, rel_prefix_len, rel_prefix],
                )
            };
            if let Ok(n) = res {
                affected += n;
            }
        }
        let _ = tx.execute(
            "DELETE FROM tracks WHERE track_id NOT IN (SELECT DISTINCT track_id FROM audio_files)",
            [],
        );

        let _ = tx.commit();
        affected
    }

    /// Reconcile mounted roots on the current OS (e.g. drive letter D:\ -> E:\ or Mac <-> Windows),
    /// updating `library_roots.last_mount_path` and `qt_cache` whenever a known `root_id` is mounted at a new path.
    pub fn sync_mounted_roots(&mut self, stream_download_dir: Option<&str>) -> usize {
        self.detected_roots = crate::similarity::roots::detect_known_roots(stream_download_dir);
        let detected = self.detected_roots.clone();
        let now = now_ts();
        let mut updated_files = 0usize;

        for root in &detected {
            let prev_mount: Option<String> = self
                .conn
                .query_row(
                    "SELECT last_mount_path FROM library_roots WHERE root_id = ?1 LIMIT 1",
                    params![&root.root_id],
                    |r| r.get(0),
                )
                .optional()
                .ok()
                .flatten();

            let _ = self.conn.execute(
                "INSERT INTO library_roots (root_id, volume_uuid, label, last_mount_path, kind, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(root_id) DO UPDATE SET
                    volume_uuid = CASE WHEN excluded.volume_uuid != '' THEN excluded.volume_uuid ELSE library_roots.volume_uuid END,
                    label = CASE WHEN excluded.label != '' THEN excluded.label ELSE library_roots.label END,
                    last_mount_path = excluded.last_mount_path,
                    kind = excluded.kind,
                    updated_at = excluded.updated_at",
                params![&root.root_id, &root.volume_uuid, &root.label, &root.mount_path, &root.kind, now],
            );
            self.root_mounts.insert(root.root_id.clone(), root.mount_path.clone());

            if let Some(old_mount) = prev_mount {
                if !old_mount.is_empty() && old_mount != root.mount_path {
                    updated_files += self.on_root_mount_changed(&root.root_id, &old_mount, &root.mount_path);
                }
            }
        }
        updated_files
    }

    fn on_root_mount_changed(&mut self, root_id: &str, old_mount_path: &str, new_mount_path: &str) -> usize {
        self.root_mounts.insert(root_id.to_string(), new_mount_path.to_string());
        let n = self
            .conn
            .execute(
                "UPDATE audio_files SET availability_status = 'available' WHERE root_id = ?1",
                params![root_id],
            )
            .unwrap_or(0);

        if !old_mount_path.is_empty() && old_mount_path != new_mount_path {
            let old_prefix = Self::dir_prefix(old_mount_path);
            let new_prefix = Self::dir_prefix(new_mount_path);
            let old_len = old_prefix.chars().count() as i64;
            if let Ok(tx) = self.conn.transaction() {
                let mut qt_rows: Vec<(String, i64, i64, String)> = Vec::new();
                if let Ok(mut stmt) = tx.prepare_cached(
                    "SELECT path, mtime_sec, file_size, track_json FROM qt_cache WHERE substr(path, 1, ?1) = ?2",
                ) {
                    if let Ok(rows) = stmt.query_map(params![old_len, &old_prefix], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                    }) {
                        qt_rows.extend(rows.flatten());
                    }
                }
                for (src, mtime, fsize, json) in qt_rows {
                    if let Some(rel) = src.strip_prefix(&old_prefix) {
                        let dst = format!("{new_prefix}{rel}");
                        let updated_json = Self::rewrite_qt_json_path(&json, &dst);
                        let _ = tx.execute("DELETE FROM qt_cache WHERE path = ?1", params![src]);
                        let _ = tx.execute(
                            "INSERT INTO qt_cache (path, mtime_sec, file_size, track_json) VALUES (?1, ?2, ?3, ?4)
                             ON CONFLICT(path) DO UPDATE SET mtime_sec = excluded.mtime_sec, file_size = excluded.file_size, track_json = excluded.track_json",
                            params![dst, mtime, fsize, updated_json],
                        );
                    }
                }
                let _ = tx.commit();
            }
        }
        n
    }

    /// List all registered library roots with track & missing counts.
    pub fn list_library_roots(&self) -> Vec<LibraryRootInfo> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT r.root_id, r.volume_uuid, r.label, r.last_mount_path, r.kind,
                    COUNT(af.file_id) AS total_cnt,
                    SUM(CASE WHEN af.availability_status = 'missing' THEN 1 ELSE 0 END) AS missing_cnt
             FROM library_roots r
             LEFT JOIN audio_files af ON af.root_id = r.root_id
             GROUP BY r.root_id
             ORDER BY total_cnt DESC, r.label ASC",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map([], |r| {
            let mount: String = r.get(3)?;
            Ok(LibraryRootInfo {
                root_id: r.get(0)?,
                volume_uuid: r.get(1)?,
                label: r.get(2)?,
                mounted: !mount.is_empty() && Path::new(&mount).exists(),
                last_mount_path: mount,
                kind: r.get(4)?,
                track_count: r.get::<_, i64>(5).unwrap_or(0) as usize,
                missing_count: r.get::<_, i64>(6).unwrap_or(0) as usize,
            })
        }) else {
            return Vec::new();
        };
        rows.flatten().collect()
    }

    /// Manually relink a `library_roots` entry (e.g. cloned external HD with new UUID) to `new_mount_path`.
    pub fn relink_root(&mut self, root_id: &str, new_mount_path: &Path) -> usize {
        let old_mount = self.root_mounts.get(root_id).cloned().unwrap_or_default();
        let new_mount_str = new_mount_path.to_string_lossy().to_string();
        let now = now_ts();
        let _ = self.conn.execute(
            "UPDATE library_roots SET last_mount_path = ?2, updated_at = ?3 WHERE root_id = ?1",
            params![root_id, &new_mount_str, now],
        );
        self.on_root_mount_changed(root_id, &old_mount, &new_mount_str)
    }

    /// List sample missing file paths for Smart Relocate UI.
    pub fn list_missing_files(&self, limit: usize) -> Vec<String> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT root_id, rel_path, filename FROM audio_files WHERE availability_status = 'missing' ORDER BY filename ASC LIMIT ?1",
        ) else {
            return Vec::new();
        };
        let Ok(rows) = stmt.query_map(params![limit as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        }) else {
            return Vec::new();
        };
        rows.flatten()
            .map(|(rid, rel, fname)| self.resolve_file_path_str(&rid, &rel, &fname))
            .collect()
    }

    /// Smart Relocate: given one missing file's `old_path` and its located `new_path`,
    /// detect the common moved folder prefix and relink all sibling missing tracks in one transaction.
    pub fn relocate_missing_prefix(&mut self, old_path: &Path, new_path: &Path) -> usize {
        let old_comps: Vec<String> = old_path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();
        let new_comps: Vec<String> = new_path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect();

        // Find longest common suffix (filename + parent subfolders that kept the same relative structure)
        let mut common_suffix = 0usize;
        while common_suffix < old_comps.len()
            && common_suffix < new_comps.len()
            && old_comps[old_comps.len() - 1 - common_suffix] == new_comps[new_comps.len() - 1 - common_suffix]
        {
            common_suffix += 1;
        }

        let (old_prefix, new_prefix) = if common_suffix >= 1 {
            let mut op = PathBuf::new();
            for c in &old_comps[..old_comps.len() - common_suffix] {
                op.push(c);
            }
            let mut np = PathBuf::new();
            for c in &new_comps[..new_comps.len() - common_suffix] {
                np.push(c);
            }
            (op, np)
        } else {
            let Some(op) = old_path.parent() else { return 0 };
            let Some(np) = new_path.parent() else { return 0 };
            (op.to_path_buf(), np.to_path_buf())
        };

        let old_p_str = old_prefix.to_string_lossy().to_string();
        let new_p_str = new_prefix.to_string_lossy().to_string();
        if old_p_str.is_empty() || new_p_str.is_empty() || old_p_str == new_p_str {
            return 0;
        }

        self.sync_paths_moved(&[(old_p_str, new_p_str)])
    }
}
