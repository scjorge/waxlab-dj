use anyhow::Error;
use serde::{Deserialize, Serialize};
use songrec::SignatureGenerator;
use std::path::Path;
use std::thread::Builder;
use waxlab_player::rodio::source::UniformSourceIterator;
use waxlab_player::AudioSources;

pub struct Shazam;

impl Shazam {
    /// Recognize song on Shazam from path, returns Track, Duration
    pub fn recognize_from_file(path: impl AsRef<Path>) -> Result<(ShazamTrack, u128), Error> {
        // Load file
        let source = AudioSources::from_path(path)?;
        let duration = source.duration();
        let conv = UniformSourceIterator::new(source.get_source()?, 1, 16000);
        // Get 12s part from middle
        let buffer = if duration >= 12000 {
            // ((duration / 1000) * 16KHz) / 2 (half duration) - (6 * 16KHz) seconds.
            conv.skip((duration * 8 - 96000) as usize)
                .take(16000 * 12)
                .collect::<Vec<i16>>()
        } else {
            conv.collect::<Vec<i16>>()
        };
        // Calculating singnature requires 6MB stack, because it allocates >2MB of buffers for some reason
        let signature = Builder::new()
            .stack_size(1024 * 1024 * 6)
            .spawn(move || SignatureGenerator::make_signature_from_buffer(&buffer))?
            .join()
            .map_err(|_| anyhow!("Shazam signature thread panicked"))?;
        let response = songrec::recognize_song_from_signature(&signature, 0).map_err(|e| anyhow!("{e:?}"))?;
        let response: ShazamResponse = serde_json::from_value(response)?;
        let track = response.track.ok_or(anyhow!("Shazam returned no matches!"))?;
        Ok((track, duration))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamResponse {
    pub timestamp: u64,
    pub tagid: String,
    pub track: Option<ShazamTrack>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamTrack {
    pub albumadamid: Option<String>,
    pub artists: Option<Vec<ShazamSmall>>,
    pub genres: Option<ShazamGenres>,
    pub images: Option<ShazamImages>,
    pub isrc: Option<String>,
    pub key: String,
    pub sections: Vec<ShazamSection>,
    /// Song title
    pub title: String,
    /// Artist
    pub subtitle: String,
    pub url: String,
    pub hub: Option<ShazamHub>,
}

impl ShazamTrack {
    /// Extract an audio preview URL (e.g. Apple Music / Shazam m4a preview) if present
    pub fn preview_url(&self) -> Option<String> {
        let actions = self.hub.as_ref()?.actions.as_ref()?;
        actions.iter().find_map(|a| {
            let uri = a.uri.as_deref()?;
            if uri.starts_with("http")
                && (uri.contains(".m4a") || uri.contains(".mp3") || uri.contains("audio-ssl.itunes.apple.com"))
            {
                Some(uri.to_string())
            } else {
                None
            }
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamHub {
    pub actions: Option<Vec<ShazamHubAction>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamHubAction {
    #[serde(rename = "type")]
    pub _type: Option<String>,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamSmall {
    pub adamid: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamGenres {
    pub primary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamImages {
    pub background: String,
    pub coverart: String,
    pub coverarthq: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ShazamSection {
    MetaSection {
        metadata: Vec<ShazamMetadataSection>,
    },
    ArtistSection {
        id: String,
        name: String,
        tabname: String,
        // Has to == "ARTIST"
        #[serde(rename = "type")]
        _type: String,
    },
    Other {},
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamMetadataSection {
    pub text: String,
    pub title: String,
}

use waxlab_tagger::{
    supported_tags, AudioFileInfo, AutotaggerSource, AutotaggerSourceBuilder, PlatformCustomOptions, PlatformInfo,
    TaggerConfig, Track, TrackMatch,
};

pub struct ShazamSource;

impl AutotaggerSource for ShazamSource {
    fn match_track(&mut self, info: &AudioFileInfo, _config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error> {
        let (_, track_match) = <AudioFileInfo as crate::AudioFileInfoImpl>::shazam_with_match(&info.path)?;
        Ok(vec![track_match])
    }

    fn extend_track(&mut self, _track: &mut Track, _config: &TaggerConfig) -> Result<(), Error> {
        Ok(())
    }
}

pub struct ShazamBuilder;

impl AutotaggerSourceBuilder for ShazamBuilder {
    fn new() -> ShazamBuilder {
        ShazamBuilder
    }

    fn get_source(&mut self, _config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error> {
        Ok(Box::new(ShazamSource))
    }

    fn info(&self) -> PlatformInfo {
        PlatformInfo {
            id: "shazam".to_string(),
            name: "Shazam".to_string(),
            description: "Identify tracks by audio fingerprint (no existing tags needed)".to_string(),
            icon: include_bytes!("../assets/shazam.png"),
            max_threads: 0,
            version: "1.0.0".to_string(),
            requires_auth: false,
            supported_tags: supported_tags!(
                Title,
                Artist,
                Album,
                Genre,
                Label,
                ReleaseDate,
                AlbumArt,
                TrackId,
                ISRC,
                URL,
                Duration
            ),
            custom_options: PlatformCustomOptions::new(),
        }
    }
}
