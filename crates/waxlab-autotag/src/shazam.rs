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
        let mut buffer = if duration >= 12000 {
            // ((duration / 1000) * 16KHz) / 2 (half duration) - (6 * 16KHz) seconds.
            conv.skip((duration * 8 - 96000) as usize)
                .take(16000 * 12)
                .collect::<Vec<i16>>()
        } else {
            conv.collect::<Vec<i16>>()
        };
        // A wrong duration in the header (a VBR MP3 without its Xing frame) skips past the end:
        // the middle has (almost) no audio, so the first 12 s are used instead
        if buffer.len() < MIN_SAMPLES {
            let conv = UniformSourceIterator::new(source.get_source()?, 1, 16000);
            buffer = conv.take(16000 * 12).collect::<Vec<i16>>();
        }
        if buffer.len() < MIN_SAMPLES {
            return Err(anyhow!("Too little audio for Shazam to recognize"));
        }
        // Calculating singnature requires 6MB stack, because it allocates >2MB of buffers for some reason
        let signature = Builder::new()
            .stack_size(1024 * 1024 * 6)
            .spawn(move || SignatureGenerator::make_signature_from_buffer(&buffer))?
            .join()
            .map_err(|_| anyhow!("Shazam signature thread panicked"))?;
        let response = songrec::recognize_song_from_signature(&signature, 0).map_err(|e| anyhow!("{e:?}"))?;
        Ok((track_from_response(response)?, duration))
    }
}

/// Shortest audio worth sending: 3 s at 16 kHz
const MIN_SAMPLES: usize = 16000 * 3;

/// The matched track of a Shazam reply. A reply without a match may also lack the other fields
/// (an error reply has only `errors`): that is "no match" or Shazam's own message, never a
/// parse error about a missing field.
fn track_from_response(response: serde_json::Value) -> Result<ShazamTrack, Error> {
    let response: ShazamResponse = serde_json::from_value(response)?;
    if let Some(track) = response.track {
        return Ok(track);
    }
    let detail = response
        .errors
        .iter()
        .filter_map(|e| e.detail.as_deref().or(e.title.as_deref()))
        .collect::<Vec<_>>()
        .join("; ");
    match detail.is_empty() {
        true => Err(anyhow!("Shazam returned no matches!")),
        false => Err(anyhow!("Shazam error: {detail}")),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamResponse {
    #[serde(default)]
    pub timestamp: Option<u64>,
    #[serde(default)]
    pub tagid: Option<String>,
    #[serde(default)]
    pub track: Option<ShazamTrack>,
    #[serde(default)]
    pub errors: Vec<ShazamError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamError {
    pub title: Option<String>,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShazamTrack {
    pub albumadamid: Option<String>,
    pub artists: Option<Vec<ShazamSmall>>,
    pub genres: Option<ShazamGenres>,
    pub images: Option<ShazamImages>,
    pub isrc: Option<String>,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub sections: Vec<ShazamSection>,
    /// Song title
    #[serde(default)]
    pub title: String,
    /// Artist
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Bug: a reply without `timestamp` (Shazam's error reply) failed with "missing field
    // `timestamp`" instead of saying what Shazam answered
    #[test]
    fn a_reply_without_timestamp_is_no_match_or_shazams_message() {
        let err = track_from_response(json!({ "matches": [] })).unwrap_err().to_string();
        assert_eq!(err, "Shazam returned no matches!");
        let err = track_from_response(json!({ "errors": [{ "title": "Bad Request", "detail": "Invalid signature" }] }))
            .unwrap_err()
            .to_string();
        assert_eq!(err, "Shazam error: Invalid signature");
    }

    #[test]
    fn a_match_with_few_fields_is_read() {
        let track = track_from_response(json!({ "track": { "title": "Song", "subtitle": "Artist" } })).unwrap();
        assert_eq!((track.title.as_str(), track.subtitle.as_str()), ("Song", "Artist"));
    }
}
