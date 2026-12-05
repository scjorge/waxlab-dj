//! Track pictures and previews (moved out of `waxlab-ui` in phase 3): waveform and peaks layout,
//! caching per file version, a newer waveform cancelling an older decode, the spectrogram and the
//! stretched preview. Audio is generated with ffmpeg in a temporary folder.

use std::sync::Arc;
use waxlab_app::audioview::{self, ViewError};
use waxlab_app::testing::TestApp;
use waxlab_test_support::{Fixture, Format, TestDir};

fn f32_at(b: &[u8], i: usize) -> f32 {
    f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

#[test]
fn waveform_and_peaks_have_their_layout_and_are_cached() {
    let d = TestDir::new("audioview");
    let Some(song) = Fixture::new(Format::Wav).name("a.wav").seconds(3.0).write(d.path()) else {
        return;
    };
    let path = song.to_string_lossy().to_string();
    let app = TestApp::new();

    let wave = audioview::waveform(&app.ctx, &path).unwrap();
    let rate = f32_at(&wave, 0);
    let count = u32_at(&wave, 4) as usize;
    assert!((140.0..=160.0).contains(&rate), "{rate}");
    assert!((count as f32 - 3.0 * rate).abs() <= 2.0, "{count} buckets at {rate}/s");
    assert_eq!(wave.len(), 8 + count * 3);
    assert!(wave[8..].iter().any(|&v| v > 0), "a sine is not silence");
    assert!(
        Arc::ptr_eq(&wave, &audioview::waveform(&app.ctx, &path).unwrap()),
        "cached"
    );

    let peaks = audioview::peaks(&app.ctx, &path).unwrap();
    let secs = f32_at(&peaks, 0);
    let bins = u32_at(&peaks, 4) as usize;
    assert!((secs - 3.0).abs() < 0.05, "{secs}");
    assert!((f32_at(&peaks, 8) - 150.0).abs() < 1.0);
    assert_eq!(peaks.len(), 12 + bins * 3);
    assert!(
        Arc::ptr_eq(&peaks, &audioview::peaks(&app.ctx, &path).unwrap()),
        "cached"
    );

    // The cache belongs to the context (each app process has one)
    let other = TestApp::new();
    assert!(!Arc::ptr_eq(&wave, &audioview::waveform(&other.ctx, &path).unwrap()));

    let gone = d.join("gone.wav").to_string_lossy().to_string();
    assert!(matches!(
        audioview::waveform(&app.ctx, &gone),
        Err(ViewError::Failed(_))
    ));
    assert!(audioview::peaks(&app.ctx, &gone).is_err());
}

#[test]
fn a_superseded_waveform_decode_stops() {
    let d = TestDir::new("audioview_cancel");
    let Some(song) = Fixture::new(Format::Wav).name("long.wav").seconds(8.0).write(d.path()) else {
        return;
    };
    let path = song.to_string_lossy().to_string();
    assert_eq!(audioview::rgb_waveform(&path, &|| true), Err(ViewError::Cancelled));
    assert!(audioview::rgb_waveform(&path, &|| false).is_ok());
    assert_eq!(ViewError::Cancelled.to_string(), "cancelled");
}

#[test]
fn spectrogram_and_stretched_preview() {
    let d = TestDir::new("audioview_ffmpeg");
    let Some(song) = Fixture::new(Format::Flac).name("s.flac").seconds(2.0).write(d.path()) else {
        return;
    };
    let path = song.to_string_lossy().to_string();
    for log in [false, true] {
        let png = audioview::spectrogram(&path, log).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    }
    let wav = audioview::stretched_wav(&path, 1.5, 2).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert!(audioview::stretched_wav(&d.join("gone.flac").to_string_lossy(), 1.0, 0).is_err());
    assert!(audioview::spectrogram(&d.join("gone.flac").to_string_lossy(), false).is_err());

    assert_eq!(audioview::stretch_filter(1.0, 0), "atempo=1.00000");
    assert_eq!(audioview::stretch_filter(1.25, 0), "atempo=1.25000");
    let shifted = audioview::stretch_filter(1.0, 12);
    assert!(
        shifted.starts_with("aresample=44100,asetrate=44100*2.000000"),
        "{shifted}"
    );
    assert!(
        audioview::stretch_filter(9.0, 40).contains("asetrate=44100*2.000000"),
        "clamped"
    );
}
