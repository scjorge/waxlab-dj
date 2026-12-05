// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

use anyhow::Error;
use backtrace::Backtrace;
use chrono::{DateTime, Local, NaiveDate};
use crossterm::style::Stylize;
use directories::ProjectDirs;
use fern::colors::{Color, ColoredLevelConfig};
use fern::Dispatch;
use log::LevelFilter;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

/// Get timestamp macro
#[macro_export]
macro_rules! timestamp {
    () => {
        std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    };
}

/// Current onetagger version
pub const VERSION: &'static str = env!("CARGO_PKG_VERSION");
/// Hash of commit used to build this version
pub const COMMIT: &'static str = env!("COMMIT");

lazy_static::lazy_static! {
    /// OneTagger WebServer port, can be overriden with `ONETAGGER_PORT` env variable
    pub static ref PORT: usize = std::env::var("ONETAGGER_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(36913);
    /// Saved tokens and such from WebServer so other modules can access it
    pub static ref WEBSERVER_CALLBACKS: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
}

pub const LOG_RETENTION_DAYS: i64 = 15;

struct DailyLogWriter {
    log_dir: PathBuf,
    current_date: NaiveDate,
    file: File,
}

impl DailyLogWriter {
    fn open_for_date(log_dir: &Path, date: NaiveDate) -> Result<File, std::io::Error> {
        let filename = format!("waxlab-dj-{}.log", date.format("%Y-%m-%d"));
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_dir.join(filename))
    }

    fn new(log_dir: PathBuf) -> Result<Self, std::io::Error> {
        let current_date = Local::now().date_naive();
        let file = Self::open_for_date(&log_dir, current_date)?;
        Ok(Self {
            log_dir,
            current_date,
            file,
        })
    }
}

impl Write for DailyLogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let today = Local::now().date_naive();
        if today != self.current_date {
            let _ = self.file.flush();
            self.file = Self::open_for_date(&self.log_dir, today)?;
            self.current_date = today;
            cleanup_old_files(&self.log_dir, LOG_RETENTION_DAYS);
            cleanup_old_files(&self.log_dir.join("runs"), LOG_RETENTION_DAYS);
        }
        self.file.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

/// Remove regular files in `dir` older than `max_age_days`
pub fn cleanup_old_files(dir: &Path, max_age_days: i64) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let max_age = Duration::from_secs((max_age_days.max(0) as u64) * 24 * 60 * 60);
    let Some(cutoff) = SystemTime::now().checked_sub(max_age) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let modified = meta.modified().or_else(|_| meta.created());
        if let Ok(ts) = modified {
            if ts < cutoff {
                let _ = waxlab_fs::delete_permanently(waxlab_fs::real(), &path);
            }
        }
    }
}

/// Move legacy root `waxlab-dj.log` and `runs/` into `log/`
fn migrate_legacy_log_layout(base_dir: &Path, log_dir: &Path, runs_dir: &Path) {
    let legacy_log = base_dir.join("waxlab-dj.log");
    if legacy_log.is_file() {
        let date_str = std::fs::metadata(&legacy_log)
            .and_then(|m| m.modified())
            .map(|t| DateTime::<Local>::from(t).format("%Y-%m-%d").to_string())
            .unwrap_or_else(|_| Local::now().format("%Y-%m-%d").to_string());
        let mut target = log_dir.join(format!("waxlab-dj-{}.log", date_str));
        if target.exists() {
            target = log_dir.join(format!("waxlab-dj-{}-legacy.log", date_str));
        }
        let _ = waxlab_fs::move_(waxlab_fs::real(), &legacy_log, &target, waxlab_fs::Conflict::Skip);
    }

    let legacy_runs = base_dir.join("runs");
    if legacy_runs.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&legacy_runs) {
            for entry in entries.flatten() {
                let src = entry.path();
                let dst = runs_dir.join(entry.file_name());
                if !dst.exists() {
                    let _ = waxlab_fs::move_(waxlab_fs::real(), &src, &dst, waxlab_fs::Conflict::Skip);
                }
            }
        }
        // Only when empty (entries skipped above stay)
        let _ = waxlab_fs::FileSystem::remove_dir(waxlab_fs::real(), &legacy_runs);
    }
}

/// A regex written in the code (not built from user input): the tests run every one, so it can't
/// fail at runtime. The single place where building one may panic.
#[allow(clippy::expect_used)]
pub fn literal_regex(pattern: &str) -> regex::Regex {
    regex::Regex::new(pattern).expect("literal regex")
}

/// Setup onetagger logging and panic hooks
///
/// When the log folder can't be created (read-only home, full drive), the app still starts and
/// logs to the console only.
pub fn setup() {
    let log_dir = match (Settings::get_log_folder(), Settings::get_runs_folder()) {
        (Ok(log_dir), Ok(runs_dir)) => {
            if let Ok(base_dir) = Settings::get_folder() {
                migrate_legacy_log_layout(&base_dir, &log_dir, &runs_dir);
            }
            cleanup_old_files(&log_dir, LOG_RETENTION_DAYS);
            cleanup_old_files(&runs_dir, LOG_RETENTION_DAYS);
            Some(log_dir)
        }
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("No log folder ({e}), logging to the console only");
            None
        }
    };
    let _ = Settings::migrate_legacy_config_file("settings.json");
    let _ = Settings::migrate_legacy_config_file("stream.json");

    // Fern logger setup
    let colors = ColoredLevelConfig::new()
        .trace(Color::White)
        .debug(Color::Blue)
        .info(Color::Green)
        .warn(Color::Yellow)
        .error(Color::Red);
    let level = if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };

    let file_log = log_dir.and_then(|dir| match DailyLogWriter::new(dir) {
        Ok(writer) => Some(writer),
        Err(e) => {
            eprintln!("Can't open the log file ({e}), logging to the console only");
            None
        }
    });
    let mut dispatch = Dispatch::new()
        .level(LevelFilter::Warn)
        .level_for("waxlab_shared", level)
        .level_for("waxlab_autotag", level)
        .level_for("waxlab_platforms", level)
        .level_for("waxlab_player", level)
        .level_for("waxlab_playlist", level)
        .level_for("waxlab_renamer", level)
        .level_for("waxlab_tag", level)
        .level_for("waxlab_dj_cli", level)
        .level_for("waxlab_dj_cli", level)
        .level_for("waxlab_tagger", level)
        .level_for("waxlab_ui", level)
        .level_for("waxlab_stream", level)
        .level_for("waxlab_dj", level)
        .level_for("onetagger", level)
        // Custom platforms
        .level_for("onetagger_custom_platform", level)
        // Songrec fork log
        .level_for("songrec", level)
        // Colored
        .chain(
            Dispatch::new()
                .format(move |out, message, record| {
                    out.finish(format_args!(
                        "{} [{}] {}: {}",
                        Local::now().format("%Y-%m-%d %H:%M:%S").to_string().bold(),
                        colors.color(record.level()),
                        record.target().bold(),
                        message
                    ))
                })
                .chain(std::io::stdout()),
        );
    // Log file
    if let Some(writer) = file_log {
        dispatch = dispatch.chain(
            Dispatch::new()
                .format(move |out, message, record| {
                    out.finish(format_args!(
                        "{} [{}] {}: {}",
                        Local::now().format("%Y-%m-%d %H:%M:%S"),
                        record.level(),
                        record.target(),
                        message
                    ))
                })
                .chain(Box::new(writer) as Box<dyn Write + Send>),
        );
    }
    // A logger already installed (a second setup call, tests) keeps working
    if let Err(e) = dispatch.apply() {
        eprintln!("Logger not installed: {e}");
    }

    // Panic hook
    std::panic::set_hook(Box::new(|p| {
        let bt = Backtrace::new();
        error!("PANIC: {}", p);
        if let Some(location) = p.location() {
            error!("LOCATION: File: {}, Line: {}", location.file(), location.line());
        }
        // Show backtrace
        if std::env::var_os("RUST_BACKTRACE").is_some() {
            debug!("BACKTRACE:\n{:?}", bt);
        }
    }));
}

/// Onetagger settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub ui: Value,
    pub version: Option<i32>,
}

impl Settings {
    // Create settings from UI json
    pub fn from_ui(ui: &Value) -> Settings {
        Settings {
            ui: ui.to_owned(),
            version: Some(2),
        }
    }

    /// Load settings from file
    pub fn load() -> Result<Settings, Error> {
        let path = Settings::get_path()?;
        let settings: Settings = serde_json::from_reader(BufReader::new(File::open(&path)?))?;

        // v1.0 are not compatible with 1.1, create backup
        if settings.version.unwrap_or(1) == 1 {
            let new_path = format!("{}-1.0.bak", &path);
            waxlab_fs::move_(
                waxlab_fs::real(),
                Path::new(&path),
                Path::new(&new_path),
                waxlab_fs::Conflict::KeepBoth,
            )?;
            info!("Backup of settings created: {}", new_path);
            return Settings::load();
        }

        Ok(settings)
    }

    /// Are devtools enabled
    pub fn devtools(&self) -> bool {
        self.ui["devtools"].as_bool().unwrap_or(false)
    }

    /// Save settings to file atomically
    pub fn save(&self) -> Result<(), Error> {
        let path = Settings::get_path()?;
        write_json_atomic(Path::new(&path), self)
    }

    /// Get app data folder
    pub fn get_folder() -> Result<PathBuf, Error> {
        // Android data dir override
        #[cfg(target_os = "android")]
        if let Ok(dir) = std::env::var("__ANDROID_DATA_DIR") {
            return Ok(PathBuf::from(dir));
        }

        // Explicit override (tests and portable setups). On Windows the default location doesn't
        // follow HOME, so this is the only way to keep tests away from the user's real data.
        if let Some(dir) = std::env::var_os("WAXLAB_DATA_DIR").filter(|d| !d.is_empty()) {
            let dir = PathBuf::from(dir);
            waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
            return Ok(dir);
        }

        let root = ProjectDirs::from("com", "WaxLabDJ", "WaxLab DJ").ok_or(anyhow!("Error getting dir!"))?;
        let new_dir = root.preference_dir();
        if !new_dir.exists() {
            // Migrate legacy OneTagger data directory if present
            if let Some(legacy_root) = ProjectDirs::from("com", "OneTagger", "OneTagger") {
                let legacy_dir = legacy_root.preference_dir();
                if legacy_dir.exists() {
                    let _ = copy_dir_recursive(legacy_dir, new_dir);
                }
            }
            if !new_dir.exists() {
                waxlab_fs::create_dir_all(waxlab_fs::real(), new_dir)?;
            }
        }
        Ok(new_dir.to_owned())
    }

    /// Get config folder (`<app_data>/config`)
    pub fn get_config_folder() -> Result<PathBuf, Error> {
        let dir = Settings::get_folder()?.join("config");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
        Ok(dir)
    }

    /// Migrate legacy root config file into `<app_data>/config/<filename>` if needed
    pub fn migrate_legacy_config_file(filename: &str) -> Result<PathBuf, Error> {
        let target = Settings::get_config_folder()?.join(filename);
        if !target.exists() {
            let legacy = Settings::get_folder()?.join(filename);
            if legacy.is_file() {
                let _ = waxlab_fs::move_(waxlab_fs::real(), &legacy, &target, waxlab_fs::Conflict::Skip);
            }
        }
        Ok(target)
    }

    /// Get log folder (`<app_data>/log`)
    pub fn get_log_folder() -> Result<PathBuf, Error> {
        let dir = Settings::get_folder()?.join("log");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
        Ok(dir)
    }

    /// Get today's active log file path (`<app_data>/log/waxlab-dj-YYYY-MM-DD.log`)
    pub fn get_current_log_path() -> Result<PathBuf, Error> {
        let filename = format!("waxlab-dj-{}.log", Local::now().format("%Y-%m-%d"));
        Ok(Settings::get_log_folder()?.join(filename))
    }

    /// Get runs folder (`<app_data>/log/runs`)
    pub fn get_runs_folder() -> Result<PathBuf, Error> {
        let dir = Settings::get_log_folder()?.join("runs");
        waxlab_fs::create_dir_all(waxlab_fs::real(), &dir)?;
        Ok(dir)
    }

    /// Get settings path (`<app_data>/config/settings.json`)
    fn get_path() -> Result<String, Error> {
        let path = Settings::migrate_legacy_config_file("settings.json")?;
        Ok(path
            .to_str()
            .ok_or(anyhow!("Error converting path to string!"))?
            .to_string())
    }
}

/// Atomically write bytes to `path` (temp + flush + rename, via waxlab-fs); creates the parent
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        waxlab_fs::create_dir_all(waxlab_fs::real(), parent)?;
    }
    waxlab_fs::write_atomic(waxlab_fs::real(), path, bytes)?;
    Ok(())
}

/// Atomically serialize `value` as pretty JSON and write to `path`
pub fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), Error> {
    let json = serde_json::to_string_pretty(value)?;
    write_atomic(path, json.as_bytes())
}

/// Copy a directory for data migration: merged, existing files kept (waxlab-fs)
fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> Result<(), Error> {
    waxlab_fs::copy(waxlab_fs::real(), src, dst, waxlab_fs::Conflict::Skip)?;
    Ok(())
}

/// Capitalize every word
/// https://stackoverflow.com/questions/38406793/why-is-capitalizing-the-first-letter-of-a-string-so-convoluted-in-rust/38406885#38406885
pub fn capitalize(input: &str) -> String {
    input
        .split(" ")
        .map(|w| {
            let mut c = w.trim().chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
