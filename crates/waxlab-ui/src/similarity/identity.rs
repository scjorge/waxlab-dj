use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;
use anyhow::Error;
use sha2::{Digest, Sha256};
use waxlab_tag::{Field, Tag};

#[derive(Debug, Clone, Default)]
pub struct TrackMetadata {
    pub artist: String,
    pub title: String,
    pub album: String,
    pub genre: String,
    pub year: Option<i32>,
    pub bpm: Option<f32>,
    pub key: Option<String>,
    pub duration_sec: f32,
}

/// Return `(file_size, mtime_sec)` for fast change detection.
pub fn get_file_stat(path: &Path) -> (u64, i64) {
    match std::fs::metadata(path) {
        Ok(m) => {
            let size = m.len();
            let mtime = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            (size, mtime)
        }
        Err(_) => (0, 0),
    }
}

/// Fast partial SHA-256 (file_size + start/middle/end 64 KB chunks) for quick relinking of moved files.
pub fn compute_partial_fast_hash(path: &Path, file_size: u64) -> Result<String, Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    hasher.update(file_size.to_le_bytes());

    const CHUNK: usize = 64 * 1024;
    let mut buf = vec![0u8; CHUNK];

    if file_size <= (CHUNK * 3) as u64 {
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
    } else {
        let offsets = [0u64, file_size / 2, file_size.saturating_sub(CHUNK as u64)];
        for off in offsets {
            file.seek(SeekFrom::Start(off))?;
            let n = file.read(&mut buf)?;
            if n > 0 {
                hasher.update(&buf[..n]);
            }
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Streaming SHA-256 hash of the physical file bytes.
pub fn compute_file_hash(path: &Path) -> Result<String, Error> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Deterministic SHA-256 hash of normalized decoded mono PCM (independent of tags/filename/path).
pub fn compute_decoded_audio_hash(samples: &[f32]) -> String {
    let mut hasher = Sha256::new();
    // Skip tiny leading/trailing silence (< -70 dBFS) so encoder padding differences don't break identity
    let threshold = 0.0003f32;
    let start = samples.iter().position(|s| s.abs() > threshold).unwrap_or(0);
    let end = samples
        .iter()
        .rposition(|s| s.abs() > threshold)
        .map(|i| i + 1)
        .unwrap_or(samples.len());
    let slice = if end > start { &samples[start..end] } else { samples };

    for &s in slice {
        let q = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        hasher.update(q.to_le_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// Compact acoustic fingerprint (hex string of band-energy transition bits) for transcode matching.
pub fn compute_acoustic_fingerprint(samples: &[f32], sample_rate: usize) -> String {
    if samples.is_empty() || sample_rate == 0 {
        return String::new();
    }
    // Divide audio into 64 coarse windows and compute 4-band RMS energy differences -> 256 bits (64 hex chars)
    let windows = 64usize;
    let step = (samples.len() / windows).max(1);
    let mut band_energies = Vec::with_capacity(windows * 4);

    for w in 0..windows {
        let start = (w * step).min(samples.len());
        let end = ((w + 1) * step).min(samples.len());
        if start >= end {
            band_energies.extend_from_slice(&[0.0f32; 4]);
            continue;
        }
        let seg = &samples[start..end];
        // Simple 1-pole low/mid/high split for fast deterministic fingerprint
        let mut lp = 0.0f32;
        let mut lp2 = 0.0f32;
        let mut e_sub = 0.0f32;
        let mut e_low = 0.0f32;
        let mut e_mid = 0.0f32;
        let mut e_high = 0.0f32;
        let a_sub = 0.06f32;
        let a_low = 0.22f32;
        let n = seg.len() as f32;

        for &x in seg {
            lp += a_sub * (x - lp);
            lp2 += a_low * (x - lp2);
            let sub = lp;
            let low = lp2 - lp;
            let mid_high = x - lp2;
            e_sub += sub * sub;
            e_low += low * low;
            e_mid += (mid_high * 0.5) * (mid_high * 0.5);
            e_high += mid_high * mid_high;
        }
        band_energies.push((e_sub / n).sqrt());
        band_energies.push((e_low / n).sqrt());
        band_energies.push((e_mid / n).sqrt());
        band_energies.push((e_high / n).sqrt());
    }

    let mut hex = String::with_capacity(windows);
    for w in 0..(windows - 1) {
        let mut nibble = 0u8;
        for b in 0..4 {
            let cur = band_energies[w * 4 + b];
            let nxt = band_energies[(w + 1) * 4 + b];
            if nxt >= cur {
                nibble |= 1 << b;
            }
        }
        hex.push_str(&format!("{:x}", nibble));
    }
    hex
}

/// Bit-level similarity [0.0, 1.0] between two hex acoustic fingerprints.
pub fn fingerprint_similarity(a: &str, b: &str) -> f32 {
    if a.is_empty() || b.is_empty() || a.len() != b.len() {
        return 0.0;
    }
    let mut matching_bits = 0u32;
    let total_bits = (a.len() * 4) as u32;
    for (ca, cb) in a.chars().zip(b.chars()) {
        if let (Some(va), Some(vb)) = (ca.to_digit(16), cb.to_digit(16)) {
            let xor = (va ^ vb) as u8;
            matching_bits += 4 - xor.count_ones();
        }
    }
    matching_bits as f32 / total_bits.max(1) as f32
}

/// Read metadata tags from file safely with filename fallback for title.
pub fn read_track_metadata(path: &Path, duration_sec: f32) -> TrackMetadata {
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();

    let mut meta = TrackMetadata {
        title: fallback_title,
        duration_sec,
        ..Default::default()
    };

    if let Ok(tag_file) = Tag::load_file(path, true) {
        let t = tag_file.tag();
        if let Some(v) = t.get_field(Field::Artist).and_then(|v| v.first().cloned()) {
            if !v.trim().is_empty() {
                meta.artist = v.trim().to_string();
            }
        }
        if let Some(v) = t.get_field(Field::Title).and_then(|v| v.first().cloned()) {
            if !v.trim().is_empty() {
                meta.title = v.trim().to_string();
            }
        }
        if let Some(v) = t.get_field(Field::Album).and_then(|v| v.first().cloned()) {
            meta.album = v.trim().to_string();
        }
        if let Some(v) = t.get_field(Field::Genre).and_then(|v| v.first().cloned()) {
            meta.genre = v.trim().to_string();
        }
        if let Some(v) = t.get_field(Field::BPM).and_then(|v| v.first().cloned()) {
            if let Ok(bpm) = v.trim().parse::<f32>() {
                if bpm > 0.0 {
                    meta.bpm = Some(bpm);
                }
            }
        }
        if let Some(v) = t.get_field(Field::Key).and_then(|v| v.first().cloned()) {
            if !v.trim().is_empty() {
                meta.key = Some(v.trim().to_string());
            }
        }
        if let Some(date) = t.get_date() {
            meta.year = Some(date.year);
        }
    }
    meta
}
