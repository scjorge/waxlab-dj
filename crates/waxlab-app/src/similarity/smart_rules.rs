//! Smart playlists: their rules as SQL, and which matching rows they show.

use super::playlists::SmartRulesConfig;
use rusqlite::types::Value;

/// The `WHERE` clause (and its parameters) of a smart playlist's rules
pub(crate) fn build_smart_where(cfg: &SmartRulesConfig) -> (String, Vec<Value>) {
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

/// The rows of a smart playlist that are inside the library, up to its limit (when positive).
/// The limit counts only those rows: applied in SQL, a "top 50" came out shorter whenever some
/// matches were outside the library folders. `rows` is lazy, so only what is shown is resolved.
pub(crate) fn first_in_library<T>(
    rows: impl Iterator<Item = T>,
    path: impl Fn(&T) -> &str,
    limit: Option<i64>,
    in_library: impl Fn(&str) -> bool,
) -> Vec<T> {
    let max = match limit {
        Some(n) if n > 0 => usize::try_from(n).unwrap_or(usize::MAX),
        _ => usize::MAX,
    };
    rows.filter(|row| in_library(path(row))).take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_limit_counts_only_tracks_inside_the_library() {
        let rows = [
            "/out/1.mp3",
            "/lib/2.mp3",
            "/out/3.mp3",
            "/lib/4.mp3",
            "/lib/5.mp3",
            "/lib/6.mp3",
        ];
        let inside = |p: &str| p.starts_with("/lib/");
        let pick = |limit| first_in_library(rows.iter().copied(), |r| r, limit, inside);
        assert_eq!(pick(Some(3)), ["/lib/2.mp3", "/lib/4.mp3", "/lib/5.mp3"]);
        assert_eq!(pick(None).len(), 4);
        assert_eq!(pick(Some(0)).len(), 4);
        assert_eq!(pick(Some(10)).len(), 4);
    }
}
