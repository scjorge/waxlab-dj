#[macro_use] extern crate log;
#[macro_use] extern crate anyhow;

use std::collections::HashMap;
use std::io::{Write, BufReader, BufWriter};
use std::sync::{Arc, Mutex};
use anyhow::Error;
use std::path::PathBuf;
use std::fs::File;
use backtrace::Backtrace;
use chrono::Local;
use directories::ProjectDirs;
use fern::Dispatch;
use fern::colors::{ColoredLevelConfig, Color};
use log::LevelFilter;
use serde::{Serialize, Deserialize};
use serde_json::Value;
use crossterm::style::Stylize;

/// Get timestamp macro
#[macro_export]
macro_rules! timestamp {
    () => {
        std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH).unwrap().as_millis()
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

/// Setup onetagger logging and panic hooks
pub fn setup() {
    // Fern logger setup
    let colors = ColoredLevelConfig::new()
        .trace(Color::White)
        .debug(Color::Blue)
        .info(Color::Green)
        .warn(Color::Yellow)
        .error(Color::Red);
    let level = if cfg!(debug_assertions) { LevelFilter::Debug } else { LevelFilter::Info };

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
                .chain(std::io::stdout())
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
                .chain(fern::log_file(Settings::get_folder().unwrap().join("waxlab-dj.log")).unwrap())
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
    pub version: Option<i32>
}

impl Settings {
    // Create settings from UI json
    pub fn from_ui(ui: &Value) -> Settings {
        Settings {
            ui: ui.to_owned(),
            version: Some(2)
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
    
    /// Save settings to file
    pub fn save(&self) -> Result<(), Error> {
        let path = Settings::get_path()?;
        let mut file = BufWriter::new(File::create(path)?);
        file.write_all(serde_json::to_string_pretty(self)?.as_bytes())?;
        Ok(())
    }

    /// Get app data folder
    pub fn get_folder() -> Result<PathBuf, Error> {
        // Android data dir override
        #[cfg(target_os = "android")]
        if let Ok(dir) = std::env::var("__ANDROID_DATA_DIR") {
            return Ok(PathBuf::from(dir));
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

    /// Get settings path
    fn get_path() -> Result<String, Error> {
        let path = Settings::get_folder()?.join("settings.json");
        Ok(path.to_str().ok_or(anyhow!("Error converting path to string!"))?.to_string())
    }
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
    input.split(" ").map(|w| {
        let mut c = w.trim().chars();
        match c.next() {
            None => String::new(),
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str()
        }
    }).collect::<Vec<_>>().join(" ")
}