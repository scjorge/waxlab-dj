#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;
#[macro_use]
extern crate lazy_static;

use anyhow::Error;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use waxlab_tagger::AudioFileInfo;

pub mod ac;
pub mod docs;
pub mod parser;

// Re-export
pub use parser::{SyntaxData, SyntaxType, TemplateParser};

/// Renamer itself
pub struct Renamer {
    template: TemplateParser,
}

impl Renamer {
    /// Create new instance
    pub fn new(template: TemplateParser) -> Renamer {
        Renamer { template }
    }

    /// Generate new filename
    pub fn generate_name(
        &mut self,
        output_dir: impl AsRef<Path>,
        info: &AudioFileInfo,
        config: &RenamerConfig,
    ) -> PathBuf {
        let mut name = self.template.evaluate(info, config);
        while name.starts_with("/") {
            name = name[1..].to_string()
        }
        if cfg!(windows) {
            name = name.replace("/", "\\");
        }
        let ext = info.path.extension().unwrap_or_default().to_string_lossy();
        output_dir.as_ref().join(format!("{name}.{ext}"))
    }

    /// Generate names - output: [(from, to),...]
    pub fn generate<I>(&mut self, files: I, config: &RenamerConfig) -> Result<Vec<(PathBuf, PathBuf)>, Error>
    where
        I: IntoIterator<Item = Result<AudioFileInfo, Error>>,
    {
        if config.template.trim().is_empty() {
            return Err(anyhow!("Missing template"));
        }
        let input_path = dunce::canonicalize(&config.path)?;
        if !input_path.exists() {
            return Err(anyhow!("Invalid path!"));
        }

        // Get output path
        let mut out_dir = config.out_dir.clone().unwrap_or(config.path.to_owned());
        if out_dir.to_string_lossy().trim().is_empty() {
            out_dir = config.path.to_owned();
        }

        let mut output = vec![];
        for file in files.into_iter() {
            // Load files
            let info = match file {
                Ok(i) => i,
                Err(e) => {
                    warn!("Failed loading file: {e}");
                    continue;
                }
            };
            let file = &info.path;

            // Get output dir
            let mut output_dir = Path::new(&out_dir).to_owned();
            if config.keep_subfolders {
                // Try to strip prefix and join with original or else fallback to parent
                output_dir = dunce::canonicalize(file)
                    .ok()
                    .map(|p| {
                        p.strip_prefix(&input_path)
                            .map(|p| p.parent().map(|p| p.to_owned()))
                            .ok()
                            .flatten()
                    })
                    .flatten()
                    .map(|p| output_dir.join(p))
                    .or_else(|| {
                        dunce::canonicalize(file)
                            .ok()
                            .map(|p| p.parent().map(|p| p.to_owned()))
                            .flatten()
                    })
                    .unwrap_or(output_dir);
            }

            let new_name = self.generate_name(output_dir, &info, config);
            output.push((file.to_owned(), new_name));
        }
        Ok(output)
    }

    /// Rename files, files = output from generate
    pub fn rename(&mut self, files: &[(PathBuf, PathBuf)], config: &RenamerConfig) -> Result<(), Error> {
        self.rename_with(files, config, || false, |_| {});
        Ok(())
    }

    /// Rename files one by one, reporting each outcome. `should_stop` is checked between files.
    pub fn rename_with(
        &mut self,
        files: &[(PathBuf, PathBuf)],
        config: &RenamerConfig,
        should_stop: impl Fn() -> bool,
        mut on_result: impl FnMut(&RenameOutcome),
    ) -> Vec<RenameOutcome> {
        let mut out = Vec::with_capacity(files.len());
        for (from, to) in files {
            if should_stop() {
                break;
            }
            let result = Self::rename_one(from, to, config);
            let outcome = RenameOutcome {
                from: from.to_owned(),
                to: to.to_owned(),
                state: match &result {
                    Ok(true) => RenameState::Done,
                    Ok(false) => RenameState::Skipped,
                    Err(_) => RenameState::Failed,
                },
                error: result.err().map(|e| e.to_string()),
            };
            on_result(&outcome);
            out.push(outcome);
        }
        out
    }

    /// Ok(true) = renamed/copied, Ok(false) = skipped (destination exists / same path)
    fn rename_one(from: &Path, to: &Path, config: &RenamerConfig) -> Result<bool, Error> {
        if from == to {
            return Ok(false);
        }
        // Template rendered from missing tags (" - .mp3", "_.flac"): renaming would throw away
        // the only meaningful name the file had
        let stem = to
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if !stem.chars().any(|c| c.is_alphanumeric()) {
            return Err(anyhow!(
                "Template produced an empty name (missing tags?): {:?}",
                to.file_name().unwrap_or_default()
            ));
        }
        // Only the letter case changes ("song.mp3" -> "Song.mp3"): on case-insensitive disks
        // (Windows, macOS) `to` "exists" because it IS the source. Plain rename does it.
        if to.exists() && waxlab_shared::sys::same_file(from, to) {
            // Two steps through a temp name: some filesystems (exFAT, SMB shares, Wine) treat
            // a direct case-only rename as a no-op
            let dir = to.parent().ok_or_else(|| anyhow!("Invalid destination"))?;
            let tmp = dir.join(format!(
                ".wl-case-{}-{}",
                std::process::id(),
                to.file_name().unwrap_or_default().to_string_lossy()
            ));
            std::fs::rename(from, &tmp)?;
            if let Err(e) = std::fs::rename(&tmp, to) {
                let _ = std::fs::rename(&tmp, from);
                return Err(e.into());
            }
            info!("Renamed (case): {to:?}");
            return Ok(true);
        }
        // Don't overwrite
        if !config.overwrite && to.exists() {
            info!("File exists, skipping: {to:?}");
            return Ok(false);
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if config.copy {
            Self::copy_atomic(from, to)?;
            info!("Copied: {to:?}");
            return Ok(true);
        }
        if std::fs::rename(from, to).is_ok() {
            info!("Renamed: {to:?}");
            return Ok(true);
        }
        // Different filesystem: copy (atomically) then delete the source
        info!("Renaming failed, might be different FS, trying to copy.");
        Self::copy_atomic(from, to)?;
        if let Err(e) = std::fs::remove_file(from) {
            warn!("Failed deleting {from:?}: {e}");
        }
        info!("Moved: {to:?}");
        Ok(true)
    }

    /// Copy into a hidden temp next to the destination, fsync, then rename into place:
    /// a crash/power loss never leaves a half copied file under the real name
    /// (the temp matches `waxlab_tag::is_safe_rewrite_temp`, so the library scan reclaims it).
    fn copy_atomic(from: &Path, to: &Path) -> Result<(), Error> {
        let dir = to.parent().ok_or_else(|| anyhow!("Invalid destination"))?;
        let stem = to.file_stem().unwrap_or_default().to_string_lossy();
        let ext = to.extension().unwrap_or_default().to_string_lossy();
        let tmp = dir.join(format!(".{stem}.wltmp-mv{}.{ext}", std::process::id()));
        let res = (|| -> Result<(), Error> {
            std::fs::copy(from, &tmp)?;
            waxlab_shared::sys::sync_file(&tmp)?;
            std::fs::rename(&tmp, to)?;
            waxlab_shared::sys::sync_dir(dir);
            Ok(())
        })();
        if res.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        res
    }

    /// Generate html from the syntax highlighting
    pub fn generate_html(&self, input: &str) -> String {
        // class prefix
        let prefix = "__renamer_";

        let mut output = String::new();
        for syntax in &self.template.syntax {
            let text = input
                .chars()
                .skip(syntax.start)
                .take(syntax.length)
                .collect::<String>()
                .replace(" ", "&nbsp;");
            let class = match syntax.syntax {
                SyntaxType::Text => "syntax_text",
                SyntaxType::String => "syntax_string",
                SyntaxType::Number => "syntax_number",
                SyntaxType::Function => "syntax_function",
                SyntaxType::Operator => "syntax_operator",
                SyntaxType::Property => "syntax_property",
                SyntaxType::Variable => "syntax_variable",
            };
            output.push_str(&format!("<span class=\"{prefix}{class}\">{text}</span>"));
        }
        output
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenameState {
    Done,
    Skipped,
    Failed,
}

/// Result of renaming a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameOutcome {
    pub from: PathBuf,
    pub to: PathBuf,
    pub state: RenameState,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenamerConfig {
    #[serde(default)]
    pub path: PathBuf,
    pub out_dir: Option<PathBuf>,
    #[serde(default)]
    pub template: String,
    pub copy: bool,
    pub subfolders: bool,
    pub overwrite: bool,
    pub separator: String,
    pub keep_subfolders: bool,
}

impl RenamerConfig {
    /// Create new instance with default properties and paths
    pub fn default_with_paths(path: impl AsRef<Path>, template: &str) -> RenamerConfig {
        RenamerConfig {
            path: path.as_ref().to_path_buf(),
            out_dir: None,
            template: template.to_string(),
            copy: false,
            overwrite: false,
            keep_subfolders: false,
            separator: ", ".to_owned(),
            subfolders: true,
        }
    }
}

/// HTML generation test
#[test]
fn generate_html() {
    let items = [
        "%artist% - %title%",
        "%track%. %artist% - %title%",
        "%artist% - %title% - %bpm% - %key%",
        "%artist% - %album%/%track% - %title%",
        "%year% - %album%/%track% - %artist% - %title%",
    ];
    for i in items {
        let renamer = Renamer::new(TemplateParser::parse(i));
        let output = renamer.generate_html(i);
        println!("{output}")
    }
}

#[cfg(test)]
mod rename_tests {
    use super::*;

    fn cfg(copy: bool, overwrite: bool) -> RenamerConfig {
        RenamerConfig {
            copy,
            overwrite,
            ..RenamerConfig::default_with_paths("", "%title%")
        }
    }

    fn tmpdir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("wl_rename_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn copy_mode_keeps_source_and_respects_overwrite() {
        let d = tmpdir("copymode");
        let a = d.join("a.mp3");
        std::fs::write(&a, b"aaa").unwrap();
        let exists = d.join("exists.mp3");
        std::fs::write(&exists, b"old").unwrap();
        let pairs = vec![(a.clone(), d.join("sub/copy.mp3")), (a.clone(), exists.clone())];
        let mut r = Renamer::new(TemplateParser::parse("%title%"));
        // Without overwrite: new copy made, existing destination untouched
        let out = r.rename_with(&pairs, &cfg(true, false), || false, |_| {});
        assert_eq!(out[0].state, RenameState::Done);
        assert_eq!(out[1].state, RenameState::Skipped);
        assert_eq!(std::fs::read(&a).unwrap(), b"aaa");
        assert_eq!(std::fs::read(d.join("sub/copy.mp3")).unwrap(), b"aaa");
        assert_eq!(std::fs::read(&exists).unwrap(), b"old");
        // With overwrite: destination replaced, source still there, no temp left behind
        let out = r.rename_with(&pairs[1..], &cfg(true, true), || false, |_| {});
        assert_eq!(out[0].state, RenameState::Done);
        assert_eq!(std::fs::read(&exists).unwrap(), b"aaa");
        assert!(a.exists());
        let hidden = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
            .count();
        assert_eq!(hidden, 0);
    }

    #[test]
    fn stop_before_start_renames_nothing() {
        let d = tmpdir("stopped");
        let a = d.join("a.mp3");
        std::fs::write(&a, b"aaa").unwrap();
        let mut r = Renamer::new(TemplateParser::parse("%title%"));
        let out = r.rename_with(&[(a.clone(), d.join("b.mp3"))], &cfg(false, false), || true, |_| {});
        assert!(
            out.iter().all(|o| o.state != RenameState::Done),
            "{:?}",
            out.iter().map(|o| &o.state).collect::<Vec<_>>()
        );
        assert!(a.exists() && !d.join("b.mp3").exists());
    }

    #[test]
    fn case_only_rename_applies() {
        let d = tmpdir("case");
        let a = d.join("song.mp3");
        std::fs::write(&a, b"aaa").unwrap();
        // A different file that differs only by case can exist on case-sensitive disks (Linux):
        // must never be overwritten without the overwrite option
        let upper = d.join("Song.mp3");
        let case_insensitive = upper.exists();
        if !case_insensitive {
            std::fs::write(&upper, b"other").unwrap();
        }
        let mut r = Renamer::new(TemplateParser::parse("%title%"));
        let out = r.rename_with(&[(a.clone(), upper.clone())], &cfg(false, false), || false, |_| {});
        let names: Vec<String> = std::fs::read_dir(&d)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        if case_insensitive {
            assert_eq!(out[0].state, RenameState::Done);
            assert_eq!(names, vec!["Song.mp3".to_string()]);
            assert_eq!(std::fs::read(&upper).unwrap(), b"aaa");
        } else {
            assert_eq!(out[0].state, RenameState::Skipped);
            assert_eq!(std::fs::read(&upper).unwrap(), b"other");
            assert_eq!(std::fs::read(&a).unwrap(), b"aaa");
        }
    }

    #[test]
    fn empty_rendered_name_is_refused() {
        let d = tmpdir("empty");
        let a = d.join("Good Name.mp3");
        std::fs::write(&a, b"aaa").unwrap();
        let mut r = Renamer::new(TemplateParser::parse("%artist% - %title%"));
        let out = r.rename_with(&[(a.clone(), d.join(" - .mp3"))], &cfg(false, false), || false, |_| {});
        assert_eq!(out[0].state, RenameState::Failed);
        assert!(a.exists() && !d.join(" - .mp3").exists());
    }

    #[test]
    fn outcomes_and_no_temp_left() {
        let d = tmpdir("outcomes");
        let a = d.join("a.mp3");
        let b = d.join("b.mp3");
        let exists = d.join("exists.mp3");
        std::fs::write(&a, b"aaa").unwrap();
        std::fs::write(&b, b"bbb").unwrap();
        std::fs::write(&exists, b"old").unwrap();
        let pairs = vec![
            (a.clone(), d.join("sub/A.mp3")),
            (b.clone(), exists.clone()),
            (d.join("missing.mp3"), d.join("M.mp3")),
        ];
        let mut r = Renamer::new(TemplateParser::parse("%title%"));
        let out = r.rename_with(&pairs, &cfg(false, false), || false, |_| {});
        assert_eq!(out[0].state, RenameState::Done);
        assert_eq!(out[1].state, RenameState::Skipped);
        assert_eq!(out[2].state, RenameState::Failed);
        assert!(out[2].error.is_some());
        assert_eq!(std::fs::read(d.join("sub/A.mp3")).unwrap(), b"aaa");
        assert_eq!(std::fs::read(&exists).unwrap(), b"old");
        assert!(b.exists());

        // Copy mode goes through the atomic temp + rename path
        let out = r.rename_with(
            &[(b.clone(), d.join("copy/B.mp3"))],
            &cfg(true, false),
            || false,
            |_| {},
        );
        assert_eq!(out[0].state, RenameState::Done);
        assert_eq!(std::fs::read(d.join("copy/B.mp3")).unwrap(), b"bbb");
        assert!(b.exists());
        let leftovers = std::fs::read_dir(d.join("copy"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
            .count();
        assert_eq!(leftovers, 0);

        // Stop between files
        let out = r.rename_with(&[(b.clone(), d.join("x.mp3"))], &cfg(false, false), || true, |_| {});
        assert!(out.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
