use anyhow::Error;
use base64::Engine;
use image::{ImageFormat, ImageReader};
#[cfg(feature = "custom-platforms")]
use libloading::{Library, Symbol};
use serde::{Deserialize, Serialize};
#[cfg(feature = "custom-platforms")]
use serde_json::Value;
#[cfg(feature = "custom-platforms")]
use std::ffi::c_void;
use std::io::Cursor;
#[cfg(feature = "custom-platforms")]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use waxlab_platforms::{bandcamp, beatport, bpmsupreme, deezer, discogs, itunes, lrclib, musicbrainz, musixmatch};
#[cfg(feature = "custom-platforms")]
use waxlab_shared::Settings;
#[cfg(feature = "custom-platforms")]
use waxlab_tagger::custom::MatchTrackResult;
#[cfg(feature = "custom-platforms")]
use waxlab_tagger::{
    AudioFileInfo, AutotaggerSource, AutotaggerSourceBuilder, ConfigCallbackResponse, PlatformInfo, SupportedTag,
    TaggerConfig, Track, TrackMatch,
};
#[cfg(not(feature = "custom-platforms"))]
use waxlab_tagger::{AutotaggerSourceBuilder, PlatformInfo, SupportedTag};

lazy_static::lazy_static! {
    /// Globally loaded all platforms
    pub static ref AUTOTAGGER_PLATFORMS: Arc<Mutex<AutotaggerPlatforms>> = Arc::new(Mutex::new(AutotaggerPlatforms::builtin()));
}

/// For passing platform list into UI
pub struct AutotaggerPlatforms {
    pub platforms: Vec<AutotaggerPlatform>,
}

impl AutotaggerPlatforms {
    /// Get all the available platforms
    fn builtin() -> AutotaggerPlatforms {
        let mut output = vec![];

        // Built-ins
        AutotaggerPlatforms::add_builtin::<beatport::BeatportBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<crate::shazam::ShazamBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<musicbrainz::MusicBrainzBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<discogs::DiscogsBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<itunes::ITunesBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<bpmsupreme::BPMSupremeBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<bandcamp::BandcampBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<deezer::DeezerBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<musixmatch::MusixmatchBuilder>(&mut output);
        AutotaggerPlatforms::add_builtin::<lrclib::LrcLibBuilder>(&mut output);

        AutotaggerPlatforms { platforms: output }
    }

    /// Load all custom platforms
    pub fn load_all(&mut self) {
        *self = Self::builtin();
        // Custom
        #[cfg(feature = "custom-platforms")]
        match self.load_custom() {
            Ok(_) => {}
            Err(e) => warn!("Failed loading custom platforms: {e}"),
        };
    }

    /// Get the source
    pub fn get_builder(&mut self, id: &str) -> Option<&mut Box<dyn AutotaggerSourceBuilder + Send + Sync>> {
        let platform = self.platforms.iter_mut().find(|p| p.info.platform.id == id)?;
        Some(&mut platform.platform)
    }

    /// Add a builtin platform to output list
    fn add_builtin<P: AutotaggerSourceBuilder>(output: &mut Vec<AutotaggerPlatform>) {
        let info = P::new().info();
        output.push(AutotaggerPlatform {
            info: AutotaggerPlatformInfo {
                built_in: true,
                icon: match Self::reencode_image(info.icon) {
                    Ok(s) => s,
                    Err(e) => {
                        warn!("Failed generating icon for platform id: {}. {e}", info.id);
                        String::new()
                    }
                },
                supported_tags: info.supported_tags.clone(),
                requires_auth: info.requires_auth,
                platform: info,
            },
            platform: Box::new(P::new()),
        })
    }

    /// Prepare image for the UI
    fn reencode_image(data: &[u8]) -> Result<String, Error> {
        let img = ImageReader::new(Cursor::new(data)).with_guessed_format()?.decode()?;
        let mut buf = vec![];
        img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)?;
        Ok(format!(
            "data:image/png;charset=utf-8;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(buf)
        ))
    }

    /// Get custom platforms dir
    #[cfg(feature = "custom-platforms")]
    fn platforms_dir() -> Result<PathBuf, Error> {
        let folder = Settings::get_folder()?.join("platforms");
        if !folder.exists() {
            std::fs::create_dir(&folder)?;
        }
        Ok(folder)
    }

    /// Load custom platforms
    #[cfg(feature = "custom-platforms")]
    fn load_custom(&mut self) -> Result<(), Error> {
        let folder = Self::platforms_dir()?;
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            if entry.path().is_dir() {
                continue;
            }
            match CustomPlatform::open_platform(&entry.path()) {
                Ok(p) => {
                    info!(
                        "Loaded custom platform: {}@{}",
                        p.info.platform.id, p.info.platform.version
                    );
                    self.platforms.push(p);
                }
                Err(e) => {
                    error!("Failed loading custom platform from {:?}: {e}", entry.path());
                    continue;
                }
            }
        }

        Ok(())
    }
}

/// Autotagger Platform
pub struct AutotaggerPlatform {
    pub info: AutotaggerPlatformInfo,
    pub platform: Box<dyn AutotaggerSourceBuilder + Send + Sync>,
}

/// For passing platform list into UI
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutotaggerPlatformInfo {
    pub built_in: bool,
    pub platform: PlatformInfo,
    /// Encoded for UI
    pub icon: String,
    pub requires_auth: bool,
    pub supported_tags: Vec<SupportedTag>,
}

/// Wrapper for loaded custom platform
#[cfg(feature = "custom-platforms")]
pub struct CustomPlatform {
    library: Library,
    path: PathBuf,
    info: PlatformInfo,
    builder: PtrWrap,
}

#[cfg(feature = "custom-platforms")]
impl CustomPlatform {
    /// Load library
    pub fn open(path: &PathBuf) -> Result<CustomPlatform, Error> {
        let p = unsafe {
            let lib = Library::new(&path)?;
            // Check version compatibility
            let version: Symbol<*const i32> = lib.get(b"_1T_PLATFORM_COMPATIBILITY")?;
            if **version != waxlab_tagger::custom::CUSTOM_PLATFORM_COMPATIBILITY {
                warn!(
                    "Plugin is incompatible! Plugin version: {}, Supported version: {}",
                    **version,
                    waxlab_tagger::custom::CUSTOM_PLATFORM_COMPATIBILITY
                );
                return Err(anyhow!("Plugin is incompatible!"));
            }
            // Setup logging
            let logging_cb_fn: Symbol<unsafe extern "C" fn(extern "C" fn(*mut waxlab_tagger::custom::FFIRecord))> =
                lib.get(b"_1t_register_logger")?;
            logging_cb_fn(waxlab_tagger::custom::write_log);
            // Get builder
            let builder_fn: Symbol<unsafe extern "C" fn() -> *mut c_void> = lib.get(b"_1t_create_builder")?;
            let builder = builder_fn();
            // Get info
            let info_fn: Symbol<unsafe extern "C" fn(*mut std::ffi::c_void) -> *mut PlatformInfo> =
                lib.get(b"_1t_builder_info")?;
            //TODO: unsure if doesn't leak memory or cause segfaults later on
            let info = (*Box::from_raw(info_fn(builder))).clone();
            CustomPlatform {
                library: lib,
                path: path.clone(),
                info,
                builder: PtrWrap(builder),
            }
        };
        Ok(p)
    }

    /// Open and convert into Autotagger platfrom
    pub fn open_platform(path: &PathBuf) -> Result<AutotaggerPlatform, Error> {
        let lib = Self::open(path)?;
        Ok(AutotaggerPlatform {
            info: AutotaggerPlatformInfo {
                built_in: false,
                platform: lib.info.clone(),
                icon: match AutotaggerPlatforms::reencode_image(lib.info.icon) {
                    Ok(i) => i,
                    Err(e) => {
                        warn!("Failed loading custom platform icon: {e}");
                        String::new()
                    }
                },
                supported_tags: lib.info.supported_tags.clone(),
                requires_auth: lib.info.requires_auth,
            },
            platform: Box::new(lib),
        })
    }

    //TODO: BETTER WAY THAN JUST REOPENING THE DLL
    pub fn get_builder(&self) -> Result<CustomPlatform, Error> {
        Ok(Self::open(&self.path)?)
    }

    /// Get source
    fn get_source_raw(&self, config: &TaggerConfig) -> Result<CustomPlatformSource, Error> {
        let ptr = unsafe {
            let get_source_fn: Symbol<unsafe extern "C" fn(*mut c_void, &TaggerConfig) -> *mut c_void> =
                self.library.get(b"_1t_builder_get_source")?;
            let source_ptr = get_source_fn(self.builder.0, config);
            if source_ptr.is_null() {
                return Err(anyhow!("Failed creating custom platform source!"));
            }
            source_ptr
        };
        // Lifetime fix
        let match_fn = unsafe {
            let f: Symbol<unsafe extern "C" fn(*mut c_void, &AudioFileInfo, &TaggerConfig) -> *mut MatchTrackResult> =
                self.library.get(b"_1t_match_track")?;
            std::mem::transmute(f)
        };
        let extend_fn = unsafe {
            let f: Symbol<unsafe extern "C" fn(*mut c_void, &mut Track, &TaggerConfig) -> *mut MatchTrackResult> =
                self.library.get(b"_1t_extend_track")?;
            std::mem::transmute(f)
        };
        Ok(CustomPlatformSource {
            ptr: PtrWrap(ptr),
            extend_fn,
            match_fn,
        })
    }

    /// Get config callback
    fn config_callback_raw(&self, name: &str, config: Value) -> Result<ConfigCallbackResponse, Error> {
        let config = Box::new(config);
        let output = unsafe {
            let f: Symbol<unsafe extern "C" fn(*mut c_void, &str, *mut Value) -> *mut ConfigCallbackResponse> =
                self.library.get(b"_1t_builder_config_callback")?;
            let response = Box::from_raw(f(self.builder.0, name, Box::into_raw(config)));
            let output = (*response).clone();
            drop(response);
            output
        };
        Ok(output)
    }
}

#[cfg(feature = "custom-platforms")]
impl Drop for CustomPlatform {
    fn drop(&mut self) {
        // Free the builder in the plugin itself
        unsafe {
            let drop_fn: Symbol<unsafe extern "C" fn(*mut std::ffi::c_void)> =
                self.library.get(b"_1t_free_builder").unwrap();
            drop_fn(self.builder.0);
        }
    }
}

#[cfg(feature = "custom-platforms")]
impl AutotaggerSourceBuilder for CustomPlatform {
    fn new() -> Self
    where
        Self: Sized,
    {
        panic!("Not used / use CustomPlatform::load()");
    }

    fn get_source(&mut self, config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error> {
        Ok(Box::new(self.get_source_raw(config)?))
    }

    fn info(&self) -> PlatformInfo {
        self.info.clone()
    }

    fn config_callback(&mut self, name: &str, config: Value) -> ConfigCallbackResponse {
        match self.config_callback_raw(name, config) {
            Ok(r) => r,
            Err(e) => ConfigCallbackResponse::Error { error: e.to_string() },
        }
    }
}

#[cfg(feature = "custom-platforms")]
struct CustomPlatformSource {
    ptr: PtrWrap,
    match_fn:
        Symbol<'static, unsafe extern "C" fn(*mut c_void, &AudioFileInfo, &TaggerConfig) -> *mut MatchTrackResult>,
    extend_fn: Symbol<'static, unsafe extern "C" fn(*mut c_void, &mut Track, &TaggerConfig) -> *mut Option<String>>,
}

#[cfg(feature = "custom-platforms")]
impl AutotaggerSource for CustomPlatformSource {
    fn match_track(&mut self, info: &AudioFileInfo, config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error> {
        unsafe {
            let f = &self.match_fn;
            let r = Box::from_raw(f(self.ptr.0, info, config));
            match *r {
                MatchTrackResult::Ok(r) => Ok(r),
                MatchTrackResult::Err(e) => Err(anyhow!("{e}")),
            }
        }
    }

    fn extend_track(&mut self, track: &mut Track, config: &TaggerConfig) -> Result<(), Error> {
        unsafe {
            let f = &self.extend_fn;
            let r = Box::from_raw(f(self.ptr.0, track, config));
            match *r {
                Some(e) => Err(anyhow!("{e}")),
                None => Ok(()),
            }
        }
    }
}

/// Pointer wrapper
#[cfg(feature = "custom-platforms")]
struct PtrWrap(pub *mut c_void);
#[cfg(feature = "custom-platforms")]
unsafe impl Send for PtrWrap {}
#[cfg(feature = "custom-platforms")]
unsafe impl Sync for PtrWrap {}
