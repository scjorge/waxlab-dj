//! [`MusicDriver`] for macOS: one small AppleScript per operation, run by `osascript` with the
//! batch as its arguments and a deadline. The scripts can't run in CI (they need Music and the
//! Automation permission): the use case is tested with a fake driver (ADR 003).

use crate::music::{MusicDriver, MusicError, MusicId};
use std::path::Path;
use std::time::Duration;

/// Longest wait for one call (a batch of files Music has to read)
const DEADLINE: Duration = Duration::from_secs(180);

const MUSIC_APPS: [&str; 2] = ["/System/Applications/Music.app", "/Applications/Music.app"];

/// The ids printed one per line (an empty line: none)
const JOIN: &str = "set AppleScript's text item delimiters to linefeed\nreturn out as text";

#[derive(Debug, Default, Clone)]
pub struct AppleScriptMusic;

impl AppleScriptMusic {
    fn run(&self, body: &str, args: &[&str]) -> Result<String, MusicError> {
        let script = format!("on run argv\n{body}\nend run");
        let mut cmd = waxlab_media::command("osascript");
        cmd.arg("-e").arg(script);
        cmd.args(args);
        let out = waxlab_media::output_with_timeout(&mut cmd, DEADLINE).map_err(|e| {
            if e.kind() == std::io::ErrorKind::TimedOut {
                MusicError::Timeout
            } else {
                MusicError::Failed(e.to_string())
            }
        })?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string());
        }
        Err(classify(&String::from_utf8_lossy(&out.stderr)))
    }

    fn lines(&self, body: &str, args: &[&str]) -> Result<Vec<String>, MusicError> {
        let text = self.run(body, args)?;
        Ok(if text.is_empty() && args.is_empty() {
            vec![]
        } else {
            text.split('\n').map(str::to_string).collect()
        })
    }
}

/// The AppleScript error number in `osascript`'s message
fn classify(stderr: &str) -> MusicError {
    if stderr.contains("-1743") {
        MusicError::PermissionDenied
    } else if stderr.contains("-1712") {
        MusicError::Timeout
    } else if stderr.contains("-1728") {
        MusicError::NotFound
    } else {
        MusicError::Failed(stderr.trim().to_string())
    }
}

fn found_or_new(kind: &str, new_at: &str) -> String {
    format!(
        "set {{pid, nm, par}} to {{item 1 of argv, item 2 of argv, item 3 of argv}}
tell application \"Music\"
    set pl to missing value
    if pid is not \"\" then
        try
            set pl to (first {kind} whose persistent ID is pid)
        end try
    end if
    if pl is missing value then
        {new_at}
    else
        if name of pl is not nm then set name of pl to nm
        if par is not \"\" then
            set cur to \"\"
            try
                set cur to persistent ID of parent of pl
            end try
            if cur is not par then move pl to (first folder playlist whose persistent ID is par)
        end if
    end if
    return persistent ID of pl
end tell"
    )
}

impl MusicDriver for AppleScriptMusic {
    fn installed(&self) -> bool {
        MUSIC_APPS.iter().any(|p| Path::new(p).exists())
    }

    fn check(&self) -> Result<(), MusicError> {
        if !self.installed() {
            return Err(MusicError::NotInstalled);
        }
        self.run("tell application \"Music\" to return (count of sources) as text", &[])
            .map(|_| ())
    }

    fn add_files(&self, paths: &[String]) -> Result<Vec<Option<MusicId>>, MusicError> {
        let body = format!(
            "set out to {{}}
tell application \"Music\"
    repeat with p in argv
        try
            set t to add (POSIX file (p as text))
            set end of out to (persistent ID of t)
        on error
            set end of out to \"\"
        end try
    end repeat
end tell
{JOIN}"
        );
        let args: Vec<&str> = paths.iter().map(String::as_str).collect();
        let ids = self.lines(&body, &args)?;
        Ok(ids.into_iter().map(|id| Some(id).filter(|i| !i.is_empty())).collect())
    }

    fn tracks_exist(&self, ids: &[MusicId]) -> Result<Vec<bool>, MusicError> {
        let body = format!(
            "set out to {{}}
tell application \"Music\"
    repeat with i in argv
        if (count of (tracks of library playlist 1 whose persistent ID is (i as text))) > 0 then
            set end of out to \"1\"
        else
            set end of out to \"0\"
        end if
    end repeat
end tell
{JOIN}"
        );
        let args: Vec<&str> = ids.iter().map(String::as_str).collect();
        Ok(self.lines(&body, &args)?.into_iter().map(|l| l == "1").collect())
    }

    fn ensure_folder(&self, id: Option<&str>, name: &str, parent: Option<&str>) -> Result<MusicId, MusicError> {
        let body = found_or_new(
            "folder playlist",
            "if par is \"\" then
            set pl to make new folder playlist with properties {name:nm}
        else
            set pl to make new folder playlist at (first folder playlist whose persistent ID is par) with properties {name:nm}
        end if",
        );
        self.run(&body, &[id.unwrap_or(""), name, parent.unwrap_or("")])
    }

    fn ensure_playlist(&self, id: Option<&str>, name: &str, parent: &str) -> Result<MusicId, MusicError> {
        let body = found_or_new(
            "user playlist",
            "set pl to make new user playlist at (first folder playlist whose persistent ID is par) with properties {name:nm}",
        );
        self.run(&body, &[id.unwrap_or(""), name, parent])
    }

    fn clear(&self, playlist: &str) -> Result<(), MusicError> {
        let body = "tell application \"Music\"
    set pl to (first user playlist whose persistent ID is (item 1 of argv))
    delete every track of pl
end tell";
        self.run(body, &[playlist]).map(|_| ())
    }

    fn append(&self, playlist: &str, tracks: &[MusicId]) -> Result<(), MusicError> {
        let body = "tell application \"Music\"
    set pl to (first user playlist whose persistent ID is (item 1 of argv))
    repeat with i from 2 to count of argv
        try
            duplicate (first track of library playlist 1 whose persistent ID is (item i of argv)) to pl
        end try
    end repeat
end tell";
        let mut args = vec![playlist];
        args.extend(tracks.iter().map(String::as_str));
        self.run(body, &args).map(|_| ())
    }

    fn count(&self, playlist: &str) -> Result<usize, MusicError> {
        let body = "tell application \"Music\" to return (count of tracks of (first user playlist whose persistent ID is (item 1 of argv))) as text";
        let text = self.run(body, &[playlist])?;
        text.trim()
            .parse()
            .map_err(|_| MusicError::Failed(format!("unexpected answer: {text}")))
    }

    fn delete_playlist(&self, id: &str) -> Result<(), MusicError> {
        let body = "tell application \"Music\"
    try
        delete (first playlist whose persistent ID is (item 1 of argv))
    end try
end tell";
        self.run(body, &[id]).map(|_| ())
    }

    fn refresh(&self, ids: &[MusicId]) -> Result<(), MusicError> {
        let body = "tell application \"Music\"
    repeat with i in argv
        try
            refresh (first track of library playlist 1 whose persistent ID is (i as text))
        end try
    end repeat
end tell";
        let args: Vec<&str> = ids.iter().map(String::as_str).collect();
        self.run(body, &args).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osascript_errors_are_classified() {
        assert_eq!(
            classify("execution error: Not authorized to send Apple events to Music. (-1743)"),
            MusicError::PermissionDenied
        );
        assert_eq!(classify("AppleEvent timed out. (-1712)"), MusicError::Timeout);
        assert_eq!(classify("Can’t get folder playlist 1. (-1728)"), MusicError::NotFound);
        assert!(matches!(classify("boom"), MusicError::Failed(m) if m == "boom"));
    }
}
