#[macro_use]
extern crate log;
#[macro_use]
extern crate anyhow;

pub use waxlab_fs::sys; // temporary re-export (refactor 1.1), removed in 1.21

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
use std::sync::atomic::{AtomicU64, Ordering};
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
                let _ = std::fs::remove_file(path);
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
        let _ = std::fs::rename(&legacy_log, &target);
    }

    let legacy_runs = base_dir.join("runs");
    if legacy_runs.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&legacy_runs) {
            for entry in entries.flatten() {
                let src = entry.path();
                let dst = runs_dir.join(entry.file_name());
                if !dst.exists() {
                    let _ = std::fs::rename(&src, &dst);
                }
            }
        }
        let _ = std::fs::remove_dir(&legacy_runs);
    }
}

/// Setup onetagger logging and panic hooks
pub fn setup() {
    let log_dir = Settings::get_log_folder().unwrap();
    let runs_dir = Settings::get_runs_folder().unwrap();
    if let Ok(base_dir) = Settings::get_folder() {
        migrate_legacy_log_layout(&base_dir, &log_dir, &runs_dir);
    }
    let _ = Settings::migrate_legacy_config_file("settings.json");
    let _ = Settings::migrate_legacy_config_file("stream.json");
    cleanup_old_files(&log_dir, LOG_RETENTION_DAYS);
    cleanup_old_files(&runs_dir, LOG_RETENTION_DAYS);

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

    Dispatch::new()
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
        )
        // Log file
        .chain(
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
                .chain(Box::new(DailyLogWriter::new(log_dir).unwrap()) as Box<dyn Write + Send>),
        )
        .apply()
        .unwrap();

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
            std::fs::copy(&path, &new_path)?;
            info!("Backup of settings created: {}", new_path);
            std::fs::remove_file(&path)?;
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
            std::fs::create_dir_all(&dir)?;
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
                std::fs::create_dir_all(new_dir)?;
            }
        }
        Ok(new_dir.to_owned())
    }

    /// Get config folder (`<app_data>/config`)
    pub fn get_config_folder() -> Result<PathBuf, Error> {
        let dir = Settings::get_folder()?.join("config");
        if !dir.exists() {
            std::fs::create_dir_all(&dir)?;
        }
        Ok(dir)
    }

    /// Migrate legacy root config file into `<app_data>/config/<filename>` if needed
    pub fn migrate_legacy_config_file(filename: &str) -> Result<PathBuf, Error> {
        let target = Settings::get_config_folder()?.join(filename);
        if !target.exists() {
            let legacy = Settings::get_folder()?.join(filename);
            if legacy.is_file() {
                let _ = std::fs::rename(&legacy, &target);
            }
        }
        Ok(target)
    }

    /// Get log folder (`<app_data>/log`)
    pub fn get_log_folder() -> Result<PathBuf, Error> {
        let dir = Settings::get_folder()?.join("log");
        if !dir.exists() {
            std::fs::create_dir_all(&dir)?;
        }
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
        if !dir.exists() {
            std::fs::create_dir_all(&dir)?;
        }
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

static ATOMIC_TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Atomically write bytes to `path` via a temp file in the same directory + `sync_all` + `rename`
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let seq = ATOMIC_TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let base = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let tmp_path = path.with_file_name(format!(".{}.{}.{}.tmp", base, std::process::id(), seq));

    let write_res = (|| -> Result<(), Error> {
        let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e);
    }

    if let Err(e) = std::fs::rename(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(e.into());
    }
    Ok(())
}

/// Atomically serialize `value` as pretty JSON and write to `path`
pub fn write_json_atomic<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<(), Error> {
    let json = serde_json::to_string_pretty(value)?;
    write_atomic(path, json.as_bytes())
}

/// Recursively copy directory contents for safe data migration
fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> Result<(), Error> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &dst_path)?;
        } else if !dst_path.exists() {
            std::fs::copy(entry.path(), dst_path)?;
        }
    }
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
