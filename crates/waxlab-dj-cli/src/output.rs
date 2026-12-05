//! What the CLI prints: the use cases' events (the same ones the GUI receives) as terminal lines.

use serde_json::Value;
use std::path::Path;

/// Prints events as they come
pub struct CliEvents {
    /// Loudness: print every analyzed track too (otherwise only each track's final state)
    pub dry_run: bool,
}

impl waxlab_app::EventSink for CliEvents {
    fn emit(&self, event: Value) {
        if event["action"] == "taggingProgress" {
            debug!("{}", event["status"]);
        }
        if let Some(line) = describe(&event, self.dry_run) {
            println!("{line}");
        }
    }
}

fn db(v: &Value) -> String {
    v.as_f64().map(|v| format!("{v:+.2}")).unwrap_or_else(|| "-".into())
}

fn name(v: &Value) -> String {
    v.as_str()
        .map(|p| {
            Path::new(p)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
        .unwrap_or_default()
}

/// The terminal line for an event (None: nothing to print)
pub fn describe(event: &Value, dry_run: bool) -> Option<String> {
    match event["action"].as_str()? {
        "startTagging" => Some(format!("Tagging {} files", event["files"])),
        "taggingDone" => Some("Tagging finished".into()),
        "loudnessStart" => Some(format!("Analyzing loudness of {} files", event["files"])),
        "loudnessProgress" => {
            let s = &event["status"];
            let t = &s["track"];
            let state = t["state"].as_str().unwrap_or_default();
            if state == "analyzed" && !dry_run {
                return None;
            }
            Some(format!(
                "[{:>3.0}%] {state} {}: {} LUFS, peak {} dBTP, track gain {} dB, album gain {} dB, applied {} dB {}",
                s["progress"].as_f64().unwrap_or_default() * 100.0,
                name(&t["path"]),
                t["loudness"]
                    .as_f64()
                    .map(|l| format!("{l:.2}"))
                    .unwrap_or_else(|| "-".into()),
                db(&t["truePeak"]),
                db(&t["trackGain"]),
                db(&t["albumGain"]),
                db(&t["appliedGain"]),
                t["error"].as_str().unwrap_or_default()
            ))
        }
        "renamerProgress" if event["outcome"]["state"] == "failed" => Some(format!(
            "Failed: {} ({})",
            event["outcome"]["from"].as_str().unwrap_or_default(),
            event["outcome"]["error"].as_str().unwrap_or_default()
        )),
        "renamerDone" => {
            if let Some(e) = event["error"].as_str() {
                return Some(format!("Renamer failed: {e}"));
            }
            let results = event["results"].as_array().cloned().unwrap_or_default();
            let count = |s: &str| results.iter().filter(|r| r["state"] == s).count();
            Some(format!(
                "Renamed {} files ({} skipped, {} failed)",
                count("done"),
                count("skipped"),
                count("failed")
            ))
        }
        "error" => Some(format!("Error: {}", event["message"].as_str().unwrap_or_default())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn loudness_lines_skip_analyzed_unless_dry_run() {
        let ev = json!({ "action": "loudnessProgress", "status": { "progress": 0.5, "track": {
            "path": "/m/a.flac", "state": "analyzed", "loudness": -9.5, "truePeak": -0.4,
            "trackGain": -8.5, "albumGain": null, "appliedGain": null, "error": null } } });
        assert_eq!(describe(&ev, false), None);
        let line = describe(&ev, true).unwrap();
        assert!(
            line.starts_with(
                "[ 50%] analyzed a.flac: -9.50 LUFS, peak -0.40 dBTP, track gain -8.50 dB, album gain - dB"
            ),
            "{line}"
        );
    }

    #[test]
    fn renamer_summary_and_failures() {
        let done = json!({ "action": "renamerDone", "stopped": false, "results": [
            { "state": "done" }, { "state": "done" }, { "state": "failed" }, { "state": "skipped" } ] });
        assert_eq!(describe(&done, false).unwrap(), "Renamed 2 files (1 skipped, 1 failed)");
        let failed = json!({ "action": "renamerProgress", "outcome": { "state": "failed", "from": "/m/x.mp3", "error": "denied" } });
        assert_eq!(describe(&failed, false).unwrap(), "Failed: /m/x.mp3 (denied)");
        let ok = json!({ "action": "renamerProgress", "outcome": { "state": "done" } });
        assert_eq!(describe(&ok, false), None);
        assert_eq!(
            describe(&json!({ "action": "renamerDone", "error": "bad template" }), false).unwrap(),
            "Renamer failed: bad template"
        );
    }

    #[test]
    fn tagging_and_unknown_events() {
        assert_eq!(
            describe(&json!({ "action": "startTagging", "files": 3 }), false).unwrap(),
            "Tagging 3 files"
        );
        assert_eq!(describe(&json!({ "action": "taggingProgress" }), false), None);
        assert_eq!(describe(&json!({ "nope": 1 }), false), None);
    }
}
