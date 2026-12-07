//! Opening the similarity database: schema creation and migrations.

use super::*;

impl SimilarityDb {
    pub(super) fn open_or_init() -> Result<Self, Error> {
        let settings_dir = Settings::get_folder()?;
        let base_dir = settings_dir.join("similarity");
        let db_dir = settings_dir.join("database");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &base_dir)?;
        waxlab_fs::create_dir_all(waxlab_fs::real(), &db_dir)?;
        let db_path = db_dir.join("library.db");
        let conn = Connection::open(&db_path)?;

        Self::init_schema(&conn)?;

        let detected_roots = crate::similarity::roots::detect_known_roots(None);
        let mut root_mounts = HashMap::new();
        if let Ok(mut stmt) = conn.prepare("SELECT root_id, last_mount_path FROM library_roots") {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                for (rid, mount) in rows.flatten() {
                    root_mounts.insert(rid, mount);
                }
            }
        }
        for r in &detected_roots {
            root_mounts
                .entry(r.root_id.clone())
                .or_insert_with(|| r.mount_path.clone());
        }

        Ok(Self {
            base_dir,
            db_path,
            conn,
            detected_roots,
            root_mounts,
        })
    }

    /// Create the tables and indexes, and run the migrations, on `conn`
    pub(super) fn init_schema(conn: &Connection) -> Result<(), Error> {
        let has_legacy_path: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('audio_files') WHERE name = 'path'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0)
            > 0;
        if has_legacy_path {
            conn.execute_batch(
                "DROP TABLE IF EXISTS audio_analyses;
                 DROP TABLE IF EXISTS audio_files;
                 DROP TABLE IF EXISTS tracks;",
            )?;
        }

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA checkpoint_fullfsync = ON;
            PRAGMA foreign_keys = ON;
            PRAGMA busy_timeout = 5000;
            PRAGMA cache_size = -64000;
            PRAGMA temp_store = MEMORY;

            CREATE TABLE IF NOT EXISTS tracks (
                track_id TEXT PRIMARY KEY,
                artist TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL DEFAULT '',
                album TEXT NOT NULL DEFAULT '',
                genre TEXT NOT NULL DEFAULT '',
                year INTEGER,
                duration_sec REAL NOT NULL DEFAULT 0,
                bpm REAL,
                key_str TEXT,
                energy REAL,
                mood TEXT NOT NULL DEFAULT '',
                comments TEXT NOT NULL DEFAULT '',
                rating INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audio_files (
                file_id TEXT PRIMARY KEY,
                track_id TEXT NOT NULL,
                root_id TEXT NOT NULL,
                rel_path TEXT NOT NULL,
                filename TEXT NOT NULL DEFAULT '',
                extension TEXT NOT NULL DEFAULT '',
                file_size INTEGER NOT NULL DEFAULT 0,
                mtime_sec INTEGER NOT NULL DEFAULT 0,
                duration_sec REAL NOT NULL DEFAULT 0,
                file_hash TEXT NOT NULL DEFAULT '',
                fast_hash TEXT NOT NULL DEFAULT '',
                decoded_audio_hash TEXT NOT NULL DEFAULT '',
                acoustic_fingerprint TEXT NOT NULL DEFAULT '',
                availability_status TEXT NOT NULL DEFAULT 'available',
                last_verified_at INTEGER NOT NULL,
                UNIQUE(root_id, rel_path),
                FOREIGN KEY(track_id) REFERENCES tracks(track_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS qt_cache (
                path TEXT PRIMARY KEY,
                mtime_sec INTEGER NOT NULL,
                file_size INTEGER NOT NULL,
                track_json TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS audio_analyses (
                analysis_id TEXT PRIMARY KEY,
                track_id TEXT NOT NULL,
                model_name TEXT NOT NULL,
                model_version TEXT NOT NULL,
                embedding_dim INTEGER NOT NULL,
                embedding_path TEXT NOT NULL,
                decoded_audio_hash TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                FOREIGN KEY(track_id) REFERENCES tracks(track_id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_audio_files_track_id ON audio_files(track_id);
            CREATE INDEX IF NOT EXISTS idx_audio_files_file_hash ON audio_files(file_hash);
            CREATE INDEX IF NOT EXISTS idx_audio_files_decoded_hash ON audio_files(decoded_audio_hash);
            CREATE INDEX IF NOT EXISTS idx_audio_files_fast_hash ON audio_files(fast_hash, file_size);
            CREATE INDEX IF NOT EXISTS idx_audio_files_file_size ON audio_files(file_size);
            CREATE INDEX IF NOT EXISTS idx_audio_files_root_id ON audio_files(root_id);
            CREATE INDEX IF NOT EXISTS idx_analyses_lookup ON audio_analyses(track_id, model_name, model_version, status);

            CREATE TABLE IF NOT EXISTS library_roots (
                root_id TEXT PRIMARY KEY,
                volume_uuid TEXT NOT NULL DEFAULT '',
                label TEXT NOT NULL DEFAULT '',
                last_mount_path TEXT NOT NULL DEFAULT '',
                kind TEXT NOT NULL DEFAULT 'folder',
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS playlist_nodes (
                node_id TEXT PRIMARY KEY,
                parent_id TEXT,
                kind TEXT NOT NULL,
                name TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                color TEXT NOT NULL DEFAULT '',
                icon TEXT NOT NULL DEFAULT '',
                smart_rules_json TEXT NOT NULL DEFAULT '',
                smart_limit INTEGER,
                smart_sort TEXT NOT NULL DEFAULT '',
                external_sync_json TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                FOREIGN KEY(parent_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS playlist_items (
                item_id TEXT PRIMARY KEY,
                playlist_id TEXT NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,
                track_id TEXT NOT NULL DEFAULT '',
                root_id TEXT NOT NULL,
                rel_path TEXT NOT NULL,
                filename TEXT NOT NULL DEFAULT '',
                artist TEXT NOT NULL DEFAULT '',
                title TEXT NOT NULL DEFAULT '',
                bpm REAL,
                key_str TEXT,
                duration_sec REAL NOT NULL DEFAULT 0,
                added_at INTEGER NOT NULL,
                external_refs_json TEXT NOT NULL DEFAULT '',
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS playlist_sync_targets (
                sync_id TEXT PRIMARY KEY,
                node_id TEXT NOT NULL,
                provider TEXT NOT NULL,
                external_id TEXT NOT NULL DEFAULT '',
                external_path TEXT NOT NULL DEFAULT '',
                sync_mode TEXT NOT NULL DEFAULT 'export',
                last_synced_at INTEGER NOT NULL DEFAULT 0,
                last_status TEXT NOT NULL DEFAULT '',
                FOREIGN KEY(node_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS smart_playlist_order (
                playlist_id TEXT NOT NULL,
                track_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, track_id),
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );

            -- The tracks' mini waveforms (spec mini-waveform.md)
            CREATE TABLE IF NOT EXISTS track_waves (
                track_id TEXT PRIMARY KEY REFERENCES tracks(track_id) ON DELETE CASCADE,
                peaks BLOB NOT NULL
            );

            CREATE TABLE IF NOT EXISTS stream_downloads (
                stream_key TEXT PRIMARY KEY,
                platform TEXT NOT NULL,
                track_id TEXT NOT NULL,
                file_path TEXT NOT NULL DEFAULT '',
                downloaded_at INTEGER NOT NULL
            );

            -- Export & Sync (spec library-export.md): the destinations, what each one's last sync
            -- left (fingerprints, the files / Music ids it owns), its history and the Music ids
            -- of the files it added
            CREATE TABLE IF NOT EXISTS export_destinations (
                dest_id TEXT PRIMARY KEY,
                config_json TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS export_items (
                dest_id TEXT NOT NULL REFERENCES export_destinations(dest_id) ON DELETE CASCADE,
                item_key TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT '',
                fingerprint TEXT NOT NULL DEFAULT '',
                tracks INTEGER NOT NULL DEFAULT 0,
                external_id TEXT NOT NULL DEFAULT '',
                synced_at INTEGER NOT NULL,
                PRIMARY KEY (dest_id, item_key)
            );
            CREATE TABLE IF NOT EXISTS export_history (
                dest_id TEXT NOT NULL REFERENCES export_destinations(dest_id) ON DELETE CASCADE,
                job_id TEXT NOT NULL,
                finished_at INTEGER NOT NULL,
                summary_json TEXT NOT NULL,
                PRIMARY KEY (dest_id, job_id)
            );
            -- The folders an M3U destination moved away from: its lists there are trashed at
            -- its next sync
            CREATE TABLE IF NOT EXISTS export_retired_folders (
                dest_id TEXT NOT NULL REFERENCES export_destinations(dest_id) ON DELETE CASCADE,
                folder TEXT NOT NULL,
                PRIMARY KEY (dest_id, folder)
            );
            CREATE TABLE IF NOT EXISTS export_music_tracks (
                dest_id TEXT NOT NULL REFERENCES export_destinations(dest_id) ON DELETE CASCADE,
                path TEXT NOT NULL,
                music_id TEXT NOT NULL,
                mtime INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (dest_id, path)
            );
            -- What an Apple Music sync wrote to each playlist (Music ids, one per line): the next
            -- sync sends only the difference
            CREATE TABLE IF NOT EXISTS export_music_playlists (
                dest_id TEXT NOT NULL REFERENCES export_destinations(dest_id) ON DELETE CASCADE,
                item_key TEXT NOT NULL,
                track_ids TEXT NOT NULL DEFAULT '',
                PRIMARY KEY (dest_id, item_key)
            );
            -- When an Apple Music destination last checked every track it added
            CREATE TABLE IF NOT EXISTS export_music_state (
                dest_id TEXT PRIMARY KEY REFERENCES export_destinations(dest_id) ON DELETE CASCADE,
                last_full_check INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_playlist_nodes_parent ON playlist_nodes(parent_id, sort_order);
            CREATE INDEX IF NOT EXISTS idx_playlist_items_pl ON playlist_items(playlist_id, position);
            CREATE INDEX IF NOT EXISTS idx_playlist_items_path ON playlist_items(root_id, rel_path);
            CREATE INDEX IF NOT EXISTS idx_playlist_sync_node ON playlist_sync_targets(node_id);
            CREATE INDEX IF NOT EXISTS idx_smart_order_pl ON smart_playlist_order(playlist_id, position);
            ",
        )?;

        let _ = conn.execute(
            "ALTER TABLE tracks ADD COLUMN effnet_styles_json TEXT NOT NULL DEFAULT ''",
            [],
        );
        let _ = conn.execute("ALTER TABLE tracks ADD COLUMN mood TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("ALTER TABLE tracks ADD COLUMN comments TEXT NOT NULL DEFAULT ''", []);
        let _ = conn.execute("ALTER TABLE tracks ADD COLUMN rating INTEGER NOT NULL DEFAULT 0", []);
        // Stat of the file when its tags were last read into `tracks`. Kept apart from
        // file_size/mtime_sec (used by the analyzer to skip unchanged audio). -1 = never read
        // with the full reader, so the next library scan refreshes it once.
        let _ = conn.execute(
            "ALTER TABLE audio_files ADD COLUMN meta_size INTEGER NOT NULL DEFAULT -1",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE audio_files ADD COLUMN meta_mtime INTEGER NOT NULL DEFAULT -1",
            [],
        );
        let _ = conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_playlist_items_track ON playlist_items(track_id)",
            [],
        );
        // Data-format migrations. v1: genre reading now resolves ID3v1 indices ("(15)" -> "Rap"):
        // drop cached Tag-view rows so they are re-read (the library refreshes via meta_* on scan).
        let user_version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap_or(0);
        if user_version < 1 {
            let _ = conn.execute("DELETE FROM qt_cache", []);
            let _ = conn.execute("UPDATE audio_files SET meta_size = -1, meta_mtime = -1", []);
            let _ = conn.execute_batch("PRAGMA user_version = 1");
        }
        // v2: rewrite stored ID3v1 genre indices ("(15)", "17") to their names.
        if user_version < 2 {
            let rows: Vec<String> = conn
                .prepare("SELECT DISTINCT genre FROM tracks WHERE genre GLOB '(*' OR (genre GLOB '[0-9]*' AND length(genre) <= 3)")
                .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0))?.collect())
                .unwrap_or_default();
            for old in rows {
                let new = waxlab_tag::id3::resolve_id3v1_genre(&old);
                if new != old {
                    let _ = conn.execute("UPDATE tracks SET genre = ?1 WHERE genre = ?2", params![new, old]);
                }
            }
            let _ = conn.execute_batch("PRAGMA user_version = 2");
        }
        // v3: energy formula v2 (gated loudness + punch; v1 saturated at 1.0 for most masters).
        // Old values are on another scale, so they're cleared; the analyzer refills them
        // (decode only, embeddings are kept) for every track whose energy is missing.
        if user_version < 3 {
            let _ = conn.execute("UPDATE tracks SET energy = NULL", []);
            let _ = conn.execute_batch("PRAGMA user_version = 3");
        }
        Ok(())
    }
}
