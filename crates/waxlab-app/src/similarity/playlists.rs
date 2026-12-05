use anyhow::{anyhow, Error};
use rusqlite::{params, types::Value, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use uuid::Uuid;
use waxlab_tag::{Field, Tag};

use super::db::{with_db, SimilarityDb};

fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistNode {
    pub node_id: String,
    pub parent_id: Option<String>,
    #[ts(type = "\"folder\" | \"playlist\" | \"smart\"")]
    pub kind: String,
    pub name: String,
    pub sort_order: i64,
    pub color: String,
    pub icon: String,
    pub smart_rules_json: String,
    pub smart_limit: Option<i64>,
    pub smart_sort: String,
    pub item_count: Option<usize>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SmartRule {
    pub field: String,
    pub op: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub value2: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmartRulesConfig {
    #[serde(default = "default_match_mode")]
    pub match_mode: String, // "all" | "any"
    #[serde(default)]
    pub rules: Vec<SmartRule>,
}

fn default_match_mode() -> String {
    "all".to_string()
}

impl Default for SmartRulesConfig {
    fn default() -> Self {
        Self {
            match_mode: "all".to_string(),
            rules: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistTrackItem {
    pub item_id: String,
    pub playlist_id: String,
    pub position: i64,
    pub track_id: String,
    pub path: String,
    pub filename: String,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub genre: String,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub energy: Option<f32>,
    pub rating: Option<u8>,
    pub mood: String,
    pub comments: String,
    pub duration_sec: f32,
    pub available: bool,
    pub analyzed: bool,
    pub added_at: i64,
    /// Item has no library track row, so rating/mood/comments must come from the file itself
    #[serde(skip)]
    pub needs_file_tags: bool,
}

fn read_extra_tags(path: &Path) -> (Option<u8>, String, String) {
    let Ok(tag_file) = Tag::load_file(path, true) else {
        return (None, String::new(), String::new());
    };
    let t = tag_file.tag();
    let rating = t.get_rating().filter(|&r| r > 0);
    let mood = t
        .get_field(Field::Mood)
        .and_then(|v| v.into_iter().find(|s| !s.trim().is_empty()))
        .map(|s| s.replace('\0', "").trim().to_string())
        .unwrap_or_default();

    let mut comments = String::new();
    for key in ["COMM", "COMMENT", "©cmt", "COMMENTS"] {
        if let Some(vals) = t.get_raw(key) {
            let cleaned: Vec<String> = vals
                .into_iter()
                .map(|s| s.replace('\0', "").trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !cleaned.is_empty() {
                comments = cleaned.join(", ");
                break;
            }
        }
    }
    (rating, mood, comments)
}

pub fn list_nodes_db(db: &SimilarityDb) -> Result<Vec<PlaylistNode>, Error> {
    let mut stmt = db.conn.prepare(
        "SELECT n.node_id, n.parent_id, n.kind, n.name, n.sort_order, n.color, n.icon,
                n.smart_rules_json, n.smart_limit, n.smart_sort, n.created_at, n.updated_at,
                (SELECT COUNT(*) FROM playlist_items pi WHERE pi.playlist_id = n.node_id) AS item_cnt
         FROM playlist_nodes n
         ORDER BY n.sort_order ASC, LOWER(n.name) ASC",
    )?;
    let rows = stmt.query_map([], |r| {
        let kind: String = r.get(2)?;
        let cnt: i64 = r.get(12)?;
        Ok(PlaylistNode {
            node_id: r.get(0)?,
            parent_id: r.get(1)?,
            kind: kind.clone(),
            name: r.get(3)?,
            sort_order: r.get(4)?,
            color: r.get(5)?,
            icon: r.get(6)?,
            smart_rules_json: r.get(7)?,
            smart_limit: r.get(8)?,
            smart_sort: r.get(9)?,
            item_count: if kind == "playlist" { Some(cnt as usize) } else { None },
            created_at: r.get(10)?,
            updated_at: r.get(11)?,
        })
    })?;
    Ok(rows.flatten().collect())
}

pub fn get_node_db(db: &SimilarityDb, node_id: &str) -> Result<PlaylistNode, Error> {
    db.conn
        .query_row(
            "SELECT n.node_id, n.parent_id, n.kind, n.name, n.sort_order, n.color, n.icon,
                    n.smart_rules_json, n.smart_limit, n.smart_sort, n.created_at, n.updated_at,
                    (SELECT COUNT(*) FROM playlist_items pi WHERE pi.playlist_id = n.node_id) AS item_cnt
             FROM playlist_nodes n WHERE n.node_id = ?1 LIMIT 1",
            params![node_id],
            |r| {
                let kind: String = r.get(2)?;
                let cnt: i64 = r.get(12)?;
                Ok(PlaylistNode {
                    node_id: r.get(0)?,
                    parent_id: r.get(1)?,
                    kind: kind.clone(),
                    name: r.get(3)?,
                    sort_order: r.get(4)?,
                    color: r.get(5)?,
                    icon: r.get(6)?,
                    smart_rules_json: r.get(7)?,
                    smart_limit: r.get(8)?,
                    smart_sort: r.get(9)?,
                    item_count: if kind == "playlist" { Some(cnt as usize) } else { None },
                    created_at: r.get(10)?,
                    updated_at: r.get(11)?,
                })
            },
        )
        .map_err(|e| anyhow!("Playlist node not found: {e}"))
}

pub fn create_node_db(
    db: &mut SimilarityDb,
    parent_id: Option<String>,
    kind: &str,
    name: &str,
    color: &str,
    smart_rules_json: &str,
    smart_limit: Option<i64>,
    smart_sort: &str,
) -> Result<PlaylistNode, Error> {
    if !matches!(kind, "folder" | "playlist" | "smart") {
        return Err(anyhow!("Invalid playlist node kind: {kind}"));
    }
    let clean_name = name.trim();
    if clean_name.is_empty() {
        return Err(anyhow!("Name cannot be empty"));
    }
    let parent_clean = parent_id.filter(|p| !p.trim().is_empty());
    if let Some(ref pid) = parent_clean {
        let p_kind: Option<String> = db
            .conn
            .query_row(
                "SELECT kind FROM playlist_nodes WHERE node_id = ?1 LIMIT 1",
                params![pid],
                |r| r.get(0),
            )
            .optional()?;
        if p_kind.as_deref() != Some("folder") {
            return Err(anyhow!("Parent must be a folder"));
        }
    }

    let max_order: i64 = db
        .conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM playlist_nodes WHERE parent_id IS ?1",
            params![parent_clean],
            |r| r.get(0),
        )
        .unwrap_or(-1);

    let nid = Uuid::new_v4().to_string();
    let now = now_ts();
    let rules_str = if kind == "smart" && smart_rules_json.trim().is_empty() {
        serde_json::to_string(&SmartRulesConfig::default())?
    } else {
        smart_rules_json.to_string()
    };

    db.conn.execute(
        "INSERT INTO playlist_nodes (node_id, parent_id, kind, name, sort_order, color, icon, smart_rules_json, smart_limit, smart_sort, external_sync_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, '', ?7, ?8, ?9, '', ?10, ?11)",
        params![
            &nid,
            &parent_clean,
            kind,
            clean_name,
            max_order + 1,
            color,
            &rules_str,
            smart_limit,
            smart_sort,
            now,
            now
        ],
    )?;

    get_node_db(db, &nid)
}

fn is_descendant(db: &SimilarityDb, candidate_parent: &str, node_id: &str) -> bool {
    let mut cur = Some(candidate_parent.to_string());
    let mut seen = HashSet::new();
    while let Some(c) = cur {
        if c == node_id {
            return true;
        }
        if !seen.insert(c.clone()) {
            break;
        }
        cur = db
            .conn
            .query_row(
                "SELECT parent_id FROM playlist_nodes WHERE node_id = ?1 LIMIT 1",
                params![&c],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()
            .ok()
            .flatten()
            .flatten();
    }
    false
}

pub fn update_node_db(
    db: &mut SimilarityDb,
    node_id: &str,
    name: Option<String>,
    parent_id: Option<Option<String>>,
    color: Option<String>,
    smart_rules_json: Option<String>,
    smart_limit: Option<Option<i64>>,
    smart_sort: Option<String>,
) -> Result<PlaylistNode, Error> {
    let existing = get_node_db(db, node_id)?;
    let new_name = name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.name);
    let new_parent = match parent_id {
        Some(opt) => {
            let clean = opt.filter(|p| !p.trim().is_empty());
            if let Some(ref pid) = clean {
                if is_descendant(db, pid, node_id) {
                    return Err(anyhow!("Cannot move folder into itself or a subfolder"));
                }
                let p_kind: Option<String> = db
                    .conn
                    .query_row(
                        "SELECT kind FROM playlist_nodes WHERE node_id = ?1 LIMIT 1",
                        params![pid],
                        |r| r.get(0),
                    )
                    .optional()?;
                if p_kind.as_deref() != Some("folder") {
                    return Err(anyhow!("Parent must be a folder"));
                }
            }
            clean
        }
        None => existing.parent_id,
    };
    let new_color = color.unwrap_or(existing.color);
    let new_rules = smart_rules_json.unwrap_or(existing.smart_rules_json);
    let new_limit = smart_limit.unwrap_or(existing.smart_limit);
    let new_sort = smart_sort.unwrap_or(existing.smart_sort);

    db.conn.execute(
        "UPDATE playlist_nodes
         SET name = ?1, parent_id = ?2, color = ?3, smart_rules_json = ?4, smart_limit = ?5, smart_sort = ?6, updated_at = ?7
         WHERE node_id = ?8",
        params![
            new_name,
            new_parent,
            new_color,
            new_rules,
            new_limit,
            new_sort,
            now_ts(),
            node_id
        ],
    )?;

    get_node_db(db, node_id)
}

pub fn delete_node_db(db: &mut SimilarityDb, node_id: &str) -> Result<(), Error> {
    db.conn
        .execute("DELETE FROM playlist_nodes WHERE node_id = ?1", params![node_id])?;
    Ok(())
}

pub fn reorder_nodes_db(
    db: &mut SimilarityDb,
    parent_id: Option<String>,
    ordered_node_ids: &[String],
) -> Result<(), Error> {
    let parent_clean = parent_id.filter(|p| !p.trim().is_empty());
    let tx = db.conn.transaction()?;
    let now = now_ts();
    for (idx, nid) in ordered_node_ids.iter().enumerate() {
        tx.execute(
            "UPDATE playlist_nodes SET parent_id = ?1, sort_order = ?2, updated_at = ?3 WHERE node_id = ?4",
            params![&parent_clean, idx as i64, now, nid],
        )?;
    }
    tx.commit()?;
    Ok(())
}

fn build_smart_where(cfg: &SmartRulesConfig) -> (String, Vec<Value>) {
    let mut clauses: Vec<String> = Vec::new();
    let mut params_vec: Vec<Value> = Vec::new();

    for rule in &cfg.rules {
        let field = rule.field.trim().to_lowercase();
        let op = rule.op.trim().to_lowercase();
        let val = rule.value.trim();
        let val2 = rule.value2.trim();

        let text_col = match field.as_str() {
            "artist" => Some("t.artist"),
            "title" => Some("t.title"),
            "album" => Some("t.album"),
            "genre" => Some("t.genre"),
            "key" => Some("COALESCE(t.key_str, '')"),
            "filename" => Some("af.filename"),
            "path" => Some("af.rel_path"),
            _ => None,
        };

        if let Some(col) = text_col {
            match op.as_str() {
                "contains" if !val.is_empty() => {
                    params_vec.push(Value::Text(format!("%{}%", val.to_lowercase())));
                    clauses.push(format!("LOWER({col}) LIKE ?{}", params_vec.len()));
                }
                "not_contains" if !val.is_empty() => {
                    params_vec.push(Value::Text(format!("%{}%", val.to_lowercase())));
                    clauses.push(format!("LOWER({col}) NOT LIKE ?{}", params_vec.len()));
                }
                "equals" => {
                    params_vec.push(Value::Text(val.to_lowercase()));
                    clauses.push(format!("LOWER({col}) = ?{}", params_vec.len()));
                }
                "starts_with" if !val.is_empty() => {
                    params_vec.push(Value::Text(format!("{}%", val.to_lowercase())));
                    clauses.push(format!("LOWER({col}) LIKE ?{}", params_vec.len()));
                }
                "is_empty" => clauses.push(format!("({col} IS NULL OR TRIM({col}) = '')")),
                "is_not_empty" => clauses.push(format!("({col} IS NOT NULL AND TRIM({col}) != '')")),
                _ => {}
            }
            continue;
        }

        let num_col = match field.as_str() {
            "bpm" => Some("t.bpm"),
            "year" => Some("CAST(t.year AS REAL)"),
            "duration" => Some("t.duration_sec"),
            "energy" => Some("t.energy"),
            _ => None,
        };
        if let Some(col) = num_col {
            let n1 = val.parse::<f64>().ok();
            let n2 = val2.parse::<f64>().ok();
            match (op.as_str(), n1, n2) {
                ("equals", Some(a), _) => {
                    params_vec.push(Value::Real(a));
                    clauses.push(format!(
                        "({col} IS NOT NULL AND ABS({col} - ?{}) < 0.05)",
                        params_vec.len()
                    ));
                }
                ("gt", Some(a), _) => {
                    params_vec.push(Value::Real(a));
                    clauses.push(format!("({col} IS NOT NULL AND {col} > ?{})", params_vec.len()));
                }
                ("gte", Some(a), _) => {
                    params_vec.push(Value::Real(a));
                    clauses.push(format!("({col} IS NOT NULL AND {col} >= ?{})", params_vec.len()));
                }
                ("lt", Some(a), _) => {
                    params_vec.push(Value::Real(a));
                    clauses.push(format!("({col} IS NOT NULL AND {col} < ?{})", params_vec.len()));
                }
                ("lte", Some(a), _) => {
                    params_vec.push(Value::Real(a));
                    clauses.push(format!("({col} IS NOT NULL AND {col} <= ?{})", params_vec.len()));
                }
                ("between", Some(a), Some(b)) => {
                    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                    params_vec.push(Value::Real(lo));
                    let p1 = params_vec.len();
                    params_vec.push(Value::Real(hi));
                    let p2 = params_vec.len();
                    clauses.push(format!("({col} IS NOT NULL AND {col} BETWEEN ?{p1} AND ?{p2})"));
                }
                _ => {}
            }
            continue;
        }

        if field == "analyzed" {
            let exists_sql =
                "EXISTS (SELECT 1 FROM audio_analyses aa WHERE aa.track_id = t.track_id AND aa.status = 'completed')";
            if op == "is_false" || val == "false" {
                clauses.push(format!("NOT {exists_sql}"));
            } else {
                clauses.push(exists_sql.to_string());
            }
        }
    }

    if clauses.is_empty() {
        return ("1 = 1".to_string(), params_vec);
    }
    let joiner = if cfg.match_mode == "any" { " OR " } else { " AND " };
    (format!("({})", clauses.join(joiner)), params_vec)
}

pub fn get_tracks_db(db: &SimilarityDb, node_id: &str) -> Result<Vec<PlaylistTrackItem>, Error> {
    let node = get_node_db(db, node_id)?;
    if node.kind == "folder" {
        return Ok(Vec::new());
    }

    if node.kind == "playlist" {
        let mut stmt = db.conn.prepare(
            "SELECT pi.item_id, pi.playlist_id, pi.position, COALESCE(t.track_id, pi.track_id), pi.root_id, pi.rel_path,
                    pi.filename,
                    COALESCE(NULLIF(t.artist, ''), pi.artist),
                    COALESCE(NULLIF(t.title, ''), pi.title),
                    COALESCE(t.album, ''),
                    COALESCE(t.genre, ''),
                    COALESCE(t.bpm, pi.bpm),
                    COALESCE(t.key_str, pi.key_str),
                    t.energy,
                    CASE WHEN t.duration_sec IS NOT NULL AND t.duration_sec > 0 THEN t.duration_sec ELSE pi.duration_sec END,
                    pi.added_at,
                    EXISTS(SELECT 1 FROM audio_analyses aa WHERE aa.track_id = t.track_id AND aa.status = 'completed') AS is_analyzed,
                    t.rating, COALESCE(t.mood, ''), COALESCE(t.comments, ''), t.track_id IS NOT NULL
             FROM playlist_items pi
             -- The file at this path is the truth (items added before indexing have no track_id)
             LEFT JOIN audio_files af ON af.root_id = pi.root_id AND af.rel_path = pi.rel_path
             LEFT JOIN tracks t ON t.track_id = COALESCE(af.track_id, NULLIF(pi.track_id, ''))
             WHERE pi.playlist_id = ?1
             ORDER BY pi.position ASC, pi.added_at ASC",
        )?;
        let rows = stmt.query_map(params![node_id], |r| {
            let root_id: String = r.get(4)?;
            let rel_path: String = r.get(5)?;
            let filename: String = r.get(6)?;
            let resolved_opt = db.resolve_file_path(&root_id, &rel_path);
            let available = matches!(resolved_opt, Some(ref p) if p.exists());
            let path = resolved_opt
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|| db.resolve_file_path_str(&root_id, &rel_path, &filename));
            Ok(PlaylistTrackItem {
                item_id: r.get(0)?,
                playlist_id: r.get(1)?,
                position: r.get(2)?,
                track_id: r.get(3)?,
                path,
                filename,
                artist: r.get(7)?,
                title: r.get(8)?,
                album: r.get(9)?,
                genre: r.get(10)?,
                bpm: r.get(11)?,
                key: r.get(12)?,
                energy: r.get(13)?,
                rating: r
                    .get::<_, Option<i64>>(17)?
                    .filter(|&v| v > 0)
                    .map(|v| v.min(255) as u8),
                mood: r.get(18)?,
                comments: r.get(19)?,
                duration_sec: r.get(14)?,
                available,
                analyzed: r.get::<_, i64>(16).unwrap_or(0) > 0,
                added_at: r.get(15)?,
                needs_file_tags: !r.get::<_, bool>(20)?,
            })
        })?;
        return Ok(rows.flatten().collect());
    }

    // Smart playlist evaluation against tracks + audio_files
    let cfg: SmartRulesConfig = serde_json::from_str(&node.smart_rules_json).unwrap_or_default();
    let (where_sql, mut params_vec) = build_smart_where(&cfg);
    let order_sql = match node.smart_sort.as_str() {
        "artist_asc" => "LOWER(t.artist) ASC, LOWER(t.title) ASC",
        "title_asc" => "LOWER(t.title) ASC, LOWER(t.artist) ASC",
        "bpm_asc" => "t.bpm ASC NULLS LAST, LOWER(t.artist) ASC",
        "bpm_desc" => "t.bpm DESC NULLS LAST, LOWER(t.artist) ASC",
        "key_asc" => "t.key_str ASC NULLS LAST, LOWER(t.artist) ASC",
        "energy_desc" => "t.energy DESC NULLS LAST, LOWER(t.artist) ASC",
        "duration_asc" => "t.duration_sec ASC, LOWER(t.artist) ASC",
        _ => "t.updated_at DESC, LOWER(t.artist) ASC",
    };
    let limit_sql = match node.smart_limit {
        Some(lim) if lim > 0 => {
            params_vec.push(Value::Integer(lim));
            format!("LIMIT ?{}", params_vec.len())
        }
        _ => String::new(),
    };

    let sql = format!(
        "SELECT t.track_id, af.root_id, af.rel_path, af.filename,
                t.artist, t.title, t.album, t.genre, t.bpm, t.key_str, t.energy, t.duration_sec, t.created_at,
                EXISTS(SELECT 1 FROM audio_analyses aa WHERE aa.track_id = t.track_id AND aa.status = 'completed') AS is_analyzed,
                t.rating, t.mood, t.comments,
                MAX((af.availability_status = 'available') * 10000000000 + af.last_verified_at) AS pick
         FROM tracks t
         JOIN audio_files af ON af.track_id = t.track_id
         WHERE {where_sql}
         GROUP BY t.track_id
         ORDER BY {order_sql}
         {limit_sql}"
    );
    let mut stmt = db.conn.prepare(&sql)?;
    let rows = stmt.query_map(rusqlite::params_from_iter(params_vec.iter()), |r| {
        let tid: String = r.get(0)?;
        let root_id: String = r.get(1)?;
        let rel_path: String = r.get(2)?;
        let filename: String = r.get(3)?;
        let resolved_opt = db.resolve_file_path(&root_id, &rel_path);
        let available = matches!(resolved_opt, Some(ref p) if p.exists());
        let path = resolved_opt
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| db.resolve_file_path_str(&root_id, &rel_path, &filename));
        Ok(PlaylistTrackItem {
            item_id: tid.clone(),
            playlist_id: node_id.to_string(),
            position: 0,
            track_id: tid,
            path,
            filename,
            artist: r.get(4)?,
            title: r.get(5)?,
            album: r.get(6)?,
            genre: r.get(7)?,
            bpm: r.get(8)?,
            key: r.get(9)?,
            energy: r.get(10)?,
            rating: r
                .get::<_, Option<i64>>(14)?
                .filter(|&v| v > 0)
                .map(|v| v.min(255) as u8),
            mood: r.get(15)?,
            comments: r.get(16)?,
            duration_sec: r.get(11)?,
            available,
            analyzed: r.get::<_, i64>(13).unwrap_or(0) > 0,
            added_at: r.get(12)?,
            needs_file_tags: false,
        })
    })?;
    let mut items: Vec<PlaylistTrackItem> = rows
        .flatten()
        .filter(|item| crate::similarity::is_path_in_library(&item.path))
        .enumerate()
        .map(|(i, mut item)| {
            item.position = i as i64;
            item
        })
        .collect();

    let mut custom_order: HashMap<String, i64> = HashMap::new();
    if let Ok(mut ord_stmt) = db
        .conn
        .prepare("SELECT track_id, position FROM smart_playlist_order WHERE playlist_id = ?1")
    {
        if let Ok(ord_rows) =
            ord_stmt.query_map(params![node_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        {
            for (tid, pos) in ord_rows.flatten() {
                custom_order.insert(tid, pos);
            }
        }
    }
    if !custom_order.is_empty() {
        items.sort_by_key(|item| custom_order.get(&item.track_id).copied().unwrap_or(i64::MAX));
        for (i, item) in items.iter_mut().enumerate() {
            item.position = i as i64;
        }
    }

    Ok(items)
}

/// All-or-nothing: one transaction (fast for big drops, and a crash never leaves half a drop)
pub fn add_tracks_db(db: &mut SimilarityDb, playlist_id: &str, paths: &[PathBuf]) -> Result<usize, Error> {
    db.conn.execute_batch("BEGIN IMMEDIATE")?;
    match add_tracks_inner(db, playlist_id, paths) {
        Ok(n) => {
            db.conn.execute_batch("COMMIT")?;
            Ok(n)
        }
        Err(e) => {
            let _ = db.conn.execute_batch("ROLLBACK");
            Err(e)
        }
    }
}

fn add_tracks_inner(db: &mut SimilarityDb, playlist_id: &str, paths: &[PathBuf]) -> Result<usize, Error> {
    let node = get_node_db(db, playlist_id)?;
    if node.kind != "playlist" {
        return Err(anyhow!("Tracks can only be added to manual playlists"));
    }
    let mut next_pos: i64 = db
        .conn
        .query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_items WHERE playlist_id = ?1",
            params![playlist_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let now = now_ts();
    let mut added = 0usize;

    for path in paths {
        let (root_id, rel_path) = db.decompose_and_register(path);
        let exists_in_pl: bool = db
            .conn
            .query_row(
                "SELECT 1 FROM playlist_items WHERE playlist_id = ?1 AND root_id = ?2 AND rel_path = ?3 LIMIT 1",
                params![playlist_id, &root_id, &rel_path],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        if exists_in_pl {
            continue;
        }

        let tid_opt = db.find_track_id_by_path(path);
        let (track_id, artist, title, bpm, key, duration_sec) = if let Some(ref tid) = tid_opt {
            if let Some(tr) = db.get_track(tid) {
                (tid.clone(), tr.artist, tr.title, tr.bpm, tr.key, tr.duration_sec)
            } else {
                let m = super::identity::read_track_metadata(path, 0.0);
                (tid.clone(), m.artist, m.title, m.bpm, m.key, m.duration_sec)
            }
        } else {
            let m = super::identity::read_track_metadata(path, 0.0);
            (String::new(), m.artist, m.title, m.bpm, m.key, m.duration_sec)
        };

        let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        let item_id = Uuid::new_v4().to_string();
        db.conn.execute(
            "INSERT INTO playlist_items (item_id, playlist_id, position, track_id, root_id, rel_path, filename, artist, title, bpm, key_str, duration_sec, added_at, external_refs_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, '')",
            params![
                item_id,
                playlist_id,
                next_pos,
                track_id,
                root_id,
                rel_path,
                filename,
                artist,
                title,
                bpm,
                key,
                duration_sec,
                now
            ],
        )?;
        next_pos += 1;
        added += 1;
    }

    if added > 0 {
        let _ = db.conn.execute(
            "UPDATE playlist_nodes SET updated_at = ?1 WHERE node_id = ?2",
            params![now, playlist_id],
        );
    }
    Ok(added)
}

pub fn remove_items_db(db: &mut SimilarityDb, playlist_id: &str, item_ids: &[String]) -> Result<usize, Error> {
    if item_ids.is_empty() {
        return Ok(0);
    }
    let tx = db.conn.transaction()?;
    let mut removed = 0usize;
    for iid in item_ids {
        removed += tx.execute(
            "DELETE FROM playlist_items WHERE playlist_id = ?1 AND item_id = ?2",
            params![playlist_id, iid],
        )?;
    }
    if removed > 0 {
        let remaining: Vec<String> = {
            let mut stmt = tx.prepare(
                "SELECT item_id FROM playlist_items WHERE playlist_id = ?1 ORDER BY position ASC, added_at ASC",
            )?;
            let rows = stmt.query_map(params![playlist_id], |r| r.get::<_, String>(0))?;
            rows.flatten().collect()
        };
        for (idx, iid) in remaining.iter().enumerate() {
            tx.execute(
                "UPDATE playlist_items SET position = ?1 WHERE item_id = ?2",
                params![idx as i64, iid],
            )?;
        }
        let _ = tx.execute(
            "UPDATE playlist_nodes SET updated_at = ?1 WHERE node_id = ?2",
            params![now_ts(), playlist_id],
        );
    }
    tx.commit()?;
    Ok(removed)
}

pub fn reorder_items_db(db: &mut SimilarityDb, playlist_id: &str, ordered_item_ids: &[String]) -> Result<(), Error> {
    let node = get_node_db(db, playlist_id)?;
    let tx = db.conn.transaction()?;
    if node.kind == "smart" {
        tx.execute(
            "DELETE FROM smart_playlist_order WHERE playlist_id = ?1",
            params![playlist_id],
        )?;
        for (idx, tid) in ordered_item_ids.iter().enumerate() {
            tx.execute(
                "INSERT OR REPLACE INTO smart_playlist_order (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
                params![playlist_id, tid, idx as i64],
            )?;
        }
    } else {
        for (idx, iid) in ordered_item_ids.iter().enumerate() {
            tx.execute(
                "UPDATE playlist_items SET position = ?1 WHERE playlist_id = ?2 AND item_id = ?3",
                params![idx as i64, playlist_id, iid],
            )?;
        }
    }
    let _ = tx.execute(
        "UPDATE playlist_nodes SET updated_at = ?1 WHERE node_id = ?2",
        params![now_ts(), playlist_id],
    );
    tx.commit()?;
    Ok(())
}

pub fn duplicate_items_db(db: &mut SimilarityDb, playlist_id: &str, item_ids: &[String]) -> Result<Vec<String>, Error> {
    let node = get_node_db(db, playlist_id)?;
    if node.kind != "playlist" {
        return Err(anyhow!("Tracks can only be duplicated inside manual playlists"));
    }
    if item_ids.is_empty() {
        return Ok(Vec::new());
    }
    let targets: HashSet<&str> = item_ids.iter().map(|s| s.as_str()).collect();
    struct ItemRow {
        item_id: String,
        track_id: String,
        root_id: String,
        rel_path: String,
        filename: String,
        artist: String,
        title: String,
        bpm: Option<f32>,
        key_str: Option<String>,
        duration_sec: f32,
        external_refs_json: String,
    }
    let existing: Vec<ItemRow> = {
        let mut stmt = db.conn.prepare(
            "SELECT item_id, track_id, root_id, rel_path, filename, artist, title, bpm, key_str, duration_sec, external_refs_json
             FROM playlist_items
             WHERE playlist_id = ?1
             ORDER BY position ASC, added_at ASC",
        )?;
        let rows = stmt.query_map(params![playlist_id], |r| {
            Ok(ItemRow {
                item_id: r.get(0)?,
                track_id: r.get(1)?,
                root_id: r.get(2)?,
                rel_path: r.get(3)?,
                filename: r.get(4)?,
                artist: r.get(5)?,
                title: r.get(6)?,
                bpm: r.get(7)?,
                key_str: r.get(8)?,
                duration_sec: r.get(9)?,
                external_refs_json: r.get(10)?,
            })
        })?;
        rows.flatten().collect()
    };

    let now = now_ts();
    let tx = db.conn.transaction()?;
    let mut next_pos: i64 = 0;
    let mut new_ids = Vec::new();
    for row in &existing {
        tx.execute(
            "UPDATE playlist_items SET position = ?1 WHERE item_id = ?2",
            params![next_pos, &row.item_id],
        )?;
        next_pos += 1;
        if targets.contains(row.item_id.as_str()) {
            let new_id = Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO playlist_items (item_id, playlist_id, position, track_id, root_id, rel_path, filename, artist, title, bpm, key_str, duration_sec, added_at, external_refs_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                params![
                    &new_id,
                    playlist_id,
                    next_pos,
                    &row.track_id,
                    &row.root_id,
                    &row.rel_path,
                    &row.filename,
                    &row.artist,
                    &row.title,
                    row.bpm,
                    &row.key_str,
                    row.duration_sec,
                    now,
                    &row.external_refs_json
                ],
            )?;
            next_pos += 1;
            new_ids.push(new_id);
        }
    }
    if !new_ids.is_empty() {
        let _ = tx.execute(
            "UPDATE playlist_nodes SET updated_at = ?1 WHERE node_id = ?2",
            params![now, playlist_id],
        );
    }
    tx.commit()?;
    Ok(new_ids)
}

pub fn export_m3u_db(db: &SimilarityDb, node_id: &str, dest_path: &Path) -> Result<usize, Error> {
    let tracks = get_tracks_db(db, node_id)?;
    let mut out = String::from("#EXTM3U\n");
    for t in &tracks {
        let dur = t.duration_sec.round() as i64;
        let label = if !t.artist.is_empty() && !t.title.is_empty() {
            format!("{} - {}", t.artist, t.title)
        } else {
            t.filename.clone()
        };
        out.push_str(&format!("#EXTINF:{dur},{label}\n{}\n", t.path));
    }
    if let Some(parent) = dest_path.parent() {
        waxlab_fs::create_dir_all(waxlab_fs::real(), parent)?;
    }
    waxlab_fs::write_atomic(waxlab_fs::real(), dest_path.as_ref(), out.as_bytes())?;
    Ok(tracks.len())
}

pub fn import_m3u_db(
    db: &mut SimilarityDb,
    m3u_path: &Path,
    parent_id: Option<String>,
    custom_name: Option<String>,
) -> Result<(PlaylistNode, usize), Error> {
    let files = waxlab_playlist::get_files_from_playlist_file(m3u_path)?;
    let name = custom_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            m3u_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Imported Playlist")
                .to_string()
        });
    let node = create_node_db(db, parent_id, "playlist", &name, "", "", None, "")?;
    let existing_files: Vec<PathBuf> = files.into_iter().filter(|p| p.exists()).collect();
    let count = add_tracks_db(db, &node.node_id, &existing_files)?;
    let updated = get_node_db(db, &node.node_id)?;
    Ok((updated, count))
}

// Public wrappers using global DB
pub fn list_nodes() -> Result<Vec<PlaylistNode>, Error> {
    with_db(|db| list_nodes_db(db))
}

pub fn create_node(
    parent_id: Option<String>,
    kind: &str,
    name: &str,
    color: &str,
    smart_rules_json: &str,
    smart_limit: Option<i64>,
    smart_sort: &str,
) -> Result<PlaylistNode, Error> {
    with_db(|db| {
        create_node_db(
            db,
            parent_id,
            kind,
            name,
            color,
            smart_rules_json,
            smart_limit,
            smart_sort,
        )
    })
}

pub fn update_node(
    node_id: &str,
    name: Option<String>,
    parent_id: Option<Option<String>>,
    color: Option<String>,
    smart_rules_json: Option<String>,
    smart_limit: Option<Option<i64>>,
    smart_sort: Option<String>,
) -> Result<PlaylistNode, Error> {
    with_db(|db| {
        update_node_db(
            db,
            node_id,
            name,
            parent_id,
            color,
            smart_rules_json,
            smart_limit,
            smart_sort,
        )
    })
}

pub fn delete_node(node_id: &str) -> Result<(), Error> {
    with_db(|db| delete_node_db(db, node_id))
}

pub fn reorder_nodes(parent_id: Option<String>, ordered_node_ids: &[String]) -> Result<Vec<PlaylistNode>, Error> {
    with_db(|db| {
        reorder_nodes_db(db, parent_id, ordered_node_ids)?;
        list_nodes_db(db)
    })
}

/// Rating/mood/comments come from the library DB (kept in sync by `on_track_tags_updated`).
/// Only items that are not in the library are read from disk, and always outside the global
/// DB lock so a big playlist on a slow drive never stalls the rest of the app.
pub fn get_tracks(node_id: &str) -> Result<Vec<PlaylistTrackItem>, Error> {
    let mut items = with_db(|db| get_tracks_db(db, node_id))?;
    for item in items.iter_mut().filter(|i| i.needs_file_tags && i.available) {
        let (rating, mood, comments) = read_extra_tags(Path::new(&item.path));
        item.rating = rating;
        item.mood = mood;
        item.comments = comments;
    }
    Ok(items)
}

pub fn add_tracks(playlist_id: &str, paths: &[PathBuf]) -> Result<usize, Error> {
    with_db(|db| add_tracks_db(db, playlist_id, paths))
}

pub fn remove_items(playlist_id: &str, item_ids: &[String]) -> Result<usize, Error> {
    with_db(|db| remove_items_db(db, playlist_id, item_ids))
}

pub fn duplicate_items(playlist_id: &str, item_ids: &[String]) -> Result<Vec<String>, Error> {
    with_db(|db| duplicate_items_db(db, playlist_id, item_ids))
}

pub fn reorder_items(playlist_id: &str, ordered_item_ids: &[String]) -> Result<(), Error> {
    with_db(|db| reorder_items_db(db, playlist_id, ordered_item_ids))
}

pub fn export_m3u(node_id: &str, dest_path: &Path) -> Result<usize, Error> {
    with_db(|db| export_m3u_db(db, node_id, dest_path))
}

pub fn import_m3u(
    m3u_path: &Path,
    parent_id: Option<String>,
    custom_name: Option<String>,
) -> Result<(PlaylistNode, usize), Error> {
    with_db(|db| import_m3u_db(db, m3u_path, parent_id, custom_name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use std::collections::HashMap;
    use std::fs;

    fn make_test_db() -> (PathBuf, SimilarityDb) {
        let tmp = std::env::temp_dir().join(format!("waxlab_pl_test_{}", Uuid::new_v4()));
        let base_dir = tmp.join("similarity");
        let db_dir = tmp.join("database");
        fs::create_dir_all(&base_dir).unwrap();
        fs::create_dir_all(&db_dir).unwrap();
        let db_path = db_dir.join("library.db");
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            CREATE TABLE tracks (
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
            CREATE TABLE audio_files (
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
                meta_size INTEGER NOT NULL DEFAULT -1,
                meta_mtime INTEGER NOT NULL DEFAULT -1,
                UNIQUE(root_id, rel_path),
                FOREIGN KEY(track_id) REFERENCES tracks(track_id) ON DELETE CASCADE
            );
            CREATE TABLE audio_analyses (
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
            CREATE TABLE library_roots (
                root_id TEXT PRIMARY KEY,
                volume_uuid TEXT NOT NULL DEFAULT '',
                label TEXT NOT NULL DEFAULT '',
                last_mount_path TEXT NOT NULL DEFAULT '',
                kind TEXT NOT NULL DEFAULT 'folder',
                updated_at INTEGER NOT NULL
            );
            CREATE TABLE playlist_nodes (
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
            CREATE TABLE playlist_items (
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
            CREATE TABLE qt_cache (
                path TEXT PRIMARY KEY,
                mtime_sec INTEGER NOT NULL,
                file_size INTEGER NOT NULL,
                track_json TEXT NOT NULL
            );
            CREATE TABLE smart_playlist_order (
                playlist_id TEXT NOT NULL,
                track_id TEXT NOT NULL,
                position INTEGER NOT NULL,
                PRIMARY KEY (playlist_id, track_id),
                FOREIGN KEY(playlist_id) REFERENCES playlist_nodes(node_id) ON DELETE CASCADE
            );
            ",
        )
        .unwrap();

        let mut root_mounts = HashMap::new();
        root_mounts.insert("@test".to_string(), tmp.to_string_lossy().to_string());
        let detected_roots = vec![crate::similarity::roots::DetectedRoot {
            root_id: "@test".to_string(),
            volume_uuid: String::new(),
            label: "Test".to_string(),
            mount_path: tmp.to_string_lossy().to_string(),
            kind: "custom".to_string(),
        }];
        let db = SimilarityDb {
            base_dir,
            db_path,
            conn,
            detected_roots,
            root_mounts,
        };
        (tmp, db)
    }

    #[test]
    fn test_playlists_folders_smart_and_m3u() {
        let (tmp, mut db) = make_test_db();
        let f1 = tmp.join("a.mp3");
        let f2 = tmp.join("b.mp3");
        fs::write(&f1, b"abc").unwrap();
        fs::write(&f2, b"def").unwrap();

        let spec = crate::similarity::model_spec(true);
        let m1 = crate::similarity::identity::TrackMetadata {
            artist: "Kaytranada".into(),
            title: "Be Your Girl".into(),
            album: "".into(),
            genre: "House".into(),
            year: Some(2016),
            bpm: Some(122.0),
            key: Some("8A".into()),
            duration_sec: 210.0,
        };
        let m2 = crate::similarity::identity::TrackMetadata {
            artist: "Daft Punk".into(),
            title: "Around The World".into(),
            album: "".into(),
            genre: "French House".into(),
            year: Some(1997),
            bpm: Some(121.0),
            key: Some("7A".into()),
            duration_sec: 420.0,
        };
        db.resolve_identity(&f1, 3, 1, "h1", "fh1", "dh1", "", &m1, 0.7, spec)
            .unwrap();
        db.resolve_identity(&f2, 3, 1, "h2", "fh2", "dh2", "", &m2, 0.8, spec)
            .unwrap();

        let folder = create_node_db(&mut db, None, "folder", "Club Sets", "#00d2bf", "", None, "").unwrap();
        let pl = create_node_db(
            &mut db,
            Some(folder.node_id.clone()),
            "playlist",
            "Warmup",
            "",
            "",
            None,
            "",
        )
        .unwrap();
        let added = add_tracks_db(&mut db, &pl.node_id, &[f1.clone(), f2.clone()]).unwrap();
        assert_eq!(added, 2);

        let items = get_tracks_db(&db, &pl.node_id).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].artist, "Kaytranada");

        // Reorder
        reorder_items_db(
            &mut db,
            &pl.node_id,
            &[items[1].item_id.clone(), items[0].item_id.clone()],
        )
        .unwrap();
        let reordered = get_tracks_db(&db, &pl.node_id).unwrap();
        assert_eq!(reordered[0].artist, "Daft Punk");

        // Smart playlist: BPM between 120 and 121.5
        let rules = serde_json::to_string(&SmartRulesConfig {
            match_mode: "all".into(),
            rules: vec![SmartRule {
                field: "bpm".into(),
                op: "between".into(),
                value: "120".into(),
                value2: "121.5".into(),
            }],
        })
        .unwrap();
        let smart = create_node_db(&mut db, None, "smart", "120-121 BPM", "", &rules, Some(50), "bpm_asc").unwrap();
        let smart_items = get_tracks_db(&db, &smart.node_id).unwrap();
        assert_eq!(smart_items.len(), 1);
        assert_eq!(smart_items[0].artist, "Daft Punk");

        // Export & import M3U8
        let m3u_path = tmp.join("export.m3u8");
        let exp_cnt = export_m3u_db(&db, &pl.node_id, &m3u_path).unwrap();
        assert_eq!(exp_cnt, 2);
        let (imp_node, imp_cnt) = import_m3u_db(&mut db, &m3u_path, None, Some("Imported".into())).unwrap();
        assert_eq!(imp_cnt, 2);
        assert_eq!(imp_node.item_count, Some(2));

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_playlist_follows_moves_and_library_metadata() {
        let (tmp, mut db) = make_test_db();
        let dir = tmp.join("Crate");
        fs::create_dir_all(&dir).unwrap();
        let f1 = dir.join("a.mp3");
        let outside = dir.join("not_in_library.mp3");
        fs::write(&f1, b"abc").unwrap();
        fs::write(&outside, b"xyz").unwrap();
        let spec = crate::similarity::model_spec(true);
        let m1 = crate::similarity::identity::TrackMetadata {
            artist: "Old Artist".into(),
            title: "Song".into(),
            duration_sec: 200.0,
            ..Default::default()
        };
        db.resolve_identity(&f1, 3, 1, "h1", "fh1", "dh1", "", &m1, 0.7, spec)
            .unwrap();
        let pl = create_node_db(&mut db, None, "playlist", "Set", "", "", None, "").unwrap();
        add_tracks_db(&mut db, &pl.node_id, &[f1.clone(), outside.clone()]).unwrap();

        // Library row is the source of truth for rating/mood (no file read under the DB lock)
        let tid = db.find_track_id_by_path(&f1).unwrap();
        db.conn
            .execute(
                "UPDATE tracks SET rating = 4, mood = 'Dark' WHERE track_id = ?1",
                params![tid],
            )
            .unwrap();
        let items = get_tracks_db(&db, &pl.node_id).unwrap();
        assert_eq!(items[0].rating, Some(4));
        assert_eq!(items[0].mood, "Dark");
        assert!(!items[0].needs_file_tags);
        assert!(
            items[1].needs_file_tags,
            "file outside the library must be read from disk"
        );

        // External tag change picked up by the scanner refreshes library + playlist copy
        let mut scanned = crate::similarity::db::ScannedTrackInput {
            path: f1.clone(),
            ..Default::default()
        };
        scanned.artist = "New Artist".into();
        scanned.title = "Song".into();
        scanned.rating = 5;
        assert_eq!(db.update_library_batch(&[scanned]), 1);
        let items = get_tracks_db(&db, &pl.node_id).unwrap();
        assert_eq!(items[0].artist, "New Artist");
        assert_eq!(items[0].rating, Some(5));
        let copy: String = db
            .conn
            .query_row(
                "SELECT artist FROM playlist_items WHERE track_id = ?1",
                params![tid],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(copy, "New Artist");

        // Rename a single file, then move the whole folder: playlist entries follow both
        let f1_renamed = dir.join("a (edit).mp3");
        fs::rename(&f1, &f1_renamed).unwrap();
        db.sync_paths_moved(&[(
            f1.to_string_lossy().to_string(),
            f1_renamed.to_string_lossy().to_string(),
        )]);
        let items = get_tracks_db(&db, &pl.node_id).unwrap();
        assert_eq!(items[0].path, f1_renamed.to_string_lossy());
        assert!(items[0].available);

        let moved_dir = tmp.join("Moved Crate");
        fs::rename(&dir, &moved_dir).unwrap();
        db.sync_paths_moved(&[(
            dir.to_string_lossy().to_string(),
            moved_dir.to_string_lossy().to_string(),
        )]);
        let items = get_tracks_db(&db, &pl.node_id).unwrap();
        assert!(items.iter().all(|i| i.available), "{items:?}");
        assert_eq!(items[0].path, moved_dir.join("a (edit).mp3").to_string_lossy());
        assert_eq!(items[1].path, moved_dir.join("not_in_library.mp3").to_string_lossy());
        assert_eq!(items[0].artist, "New Artist");

        let _ = fs::remove_dir_all(&tmp);
    }
}
