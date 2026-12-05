//! Player use case (task 3.16): loading answers the tags and duration, the waveform streams its
//! bars and ends. Audio is generated in a temporary folder; nothing is played.

use std::path::Path;
use waxlab_app::player;
use waxlab_test_support::TestDir;

fn wav(path: &Path, seconds: u32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 44100,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..44100 * seconds {
        let s = ((i as f32 * 440.0 * std::f32::consts::TAU / 44100.0).sin() * 8000.0) as i16;
        w.write_sample(s).unwrap();
        w.write_sample(s).unwrap();
    }
    w.finalize().unwrap();
}

#[test]
fn load_answers_duration_and_waveform_streams_bars() {
    let d = TestDir::new("player_load");
    let f = d.join("tone.wav");
    wav(&f, 1);
    let (msg, _source) = player::load(&f).unwrap();
    assert_eq!(msg["action"], "playerLoad");
    let ms = msg["duration"].as_u64().unwrap();
    assert!((900..=1100).contains(&ms), "{msg}");
    assert!(msg["artists"].as_array().unwrap().is_empty());

    let (rx, _cancel) = player::waveform(&f).unwrap();
    let bars: Vec<f32> = rx.iter().collect();
    assert!(!bars.is_empty() && bars.len() <= 181, "{}", bars.len());
    assert!(bars.iter().any(|b| *b > 0.0));
    assert_eq!(player::waveform_done()["action"], "waveformDone");
}

#[test]
fn missing_file_is_an_error() {
    let d = TestDir::new("player_missing");
    assert!(player::load(&d.join("nope.mp3")).is_err());
    assert!(player::waveform(&d.join("nope.mp3")).is_err());
}
