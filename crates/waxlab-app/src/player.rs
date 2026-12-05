//! Local player (task 3.16): what loading a file answers and the waveform. The audio output
//! itself (`waxlab_player::AudioPlayer`, always the system default device) belongs to the
//! connection, which keeps it across messages.

use anyhow::Error;
use serde_json::{json, Value};
use std::path::Path;
use waxlab_player::{AudioSource, AudioSources};
use waxlab_tag::{Field, Tag};

pub type Source = Box<dyn AudioSource + Send + 'static>;

/// Open a file for playback: `playerLoad {title, artists, duration}` and the source to hand to
/// the player
pub fn load(path: &Path) -> Result<(Value, Source), Error> {
    let source = AudioSources::from_path(path)?;
    let tag = Tag::load_file(path, false)?;
    let title = tag
        .tag()
        .get_field(Field::Title)
        .and_then(|i| i.first().map(String::from));
    let artists = tag.tag().get_field(Field::Artist).unwrap_or_default();
    let msg = json!({
        "action": "playerLoad",
        "title": title,
        "artists": artists,
        "duration": source.duration() as u64
    });
    Ok((msg, source))
}

/// `playerSync {playing}` (after a seek)
pub fn sync_reply(playing: bool) -> Value {
    json!({ "action": "playerSync", "playing": playing })
}

/// Bars of a file's waveform (180), streamed: the receiver yields each bar; sending `true`
/// stops the generation
pub fn waveform(path: &Path) -> Result<(std::sync::mpsc::Receiver<f32>, std::sync::mpsc::Sender<bool>), Error> {
    AudioSources::from_path(path)?.generate_waveform(180)
}

pub fn wave_message(wave: f32) -> Value {
    json!({ "action": "waveformWave", "wave": wave })
}

pub fn waveform_done() -> Value {
    json!({ "action": "waveformDone" })
}
