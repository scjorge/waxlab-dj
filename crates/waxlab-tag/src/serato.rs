use anyhow::Error;
use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine as _};
use id3::frame::{Content, EncapsulatedObject, ExtendedText};
use id3::{Encoder, Encoding, Frame, Tag as Id3Tag, TagLike, Version};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::ogg::VorbisComments;
use lofty::tag::TagType;
use mp4ameta::ident::DataIdent;
use mp4ameta::{Data as Mp4Data, Tag as Mp4Tag};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;

const SERATO_MARKERS_V2_DESC: &str = "Serato Markers2";
const SERATO_MARKERS_V1_DESC: &str = "Serato Markers_";
const SERATO_BEATGRID_DESC: &str = "Serato BeatGrid";
const SERATO_AUTOTAGS_DESC: &str = "Serato Autotags";
const WAXLAB_CUE_KEY: &str = "WAXLAB_CUE";

const FLAC_SERATO_MARKERS_V2: &str = "SERATO_MARKERS_V2";
const FLAC_SERATO_MARKERS_V1: &str = "SERATO_MARKERS";
const FLAC_SERATO_BEATGRID: &str = "SERATO_BEATGRID";
const FLAC_SERATO_AUTOTAGS: &str = "SERATO_AUTOTAGS";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct HotCuePoint {
    pub index: u8,
    pub position_ms: u32,
    pub color: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SavedLoopPoint {
    pub index: u8,
    pub start_ms: u32,
    pub end_ms: u32,
    pub color: String,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct BeatGridNonTerminalMarker {
    pub position_sec: f32,
    pub beats_till_next: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct BeatGridTerminalMarker {
    pub position_sec: f32,
    pub bpm: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SeratoBeatGrid {
    #[serde(default)]
    pub non_terminal: Vec<BeatGridNonTerminalMarker>,
    pub terminal: BeatGridTerminalMarker,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SeratoAutotags {
    #[serde(default)]
    pub bpm: Option<f64>,
    #[serde(default)]
    pub auto_gain_db: Option<f64>,
    #[serde(default)]
    pub gain_db: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TrackCueData {
    pub main_cue_ms: Option<u32>,
    #[serde(default)]
    pub hot_cues: Vec<HotCuePoint>,
    #[serde(default)]
    pub has_embedded: bool,
    #[serde(default)]
    pub has_cue_tags: bool,
    #[serde(default)]
    pub saved_loops: Option<Vec<SavedLoopPoint>>,
    #[serde(default)]
    pub track_color: Option<String>,
    #[serde(default)]
    pub bpm_lock: Option<bool>,
    #[serde(default)]
    pub beatgrid: Option<SeratoBeatGrid>,
    #[serde(default)]
    pub autotags: Option<SeratoAutotags>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RawMarkers2Entry {
    entry_type: String,
    data: Vec<u8>,
}

/// Serato 32-bit value encoded using 7 bits per byte in big-endian order.
pub fn encode_serato32(val: u32) -> [u8; 4] {
    [
        ((val >> 21) & 0x7f) as u8,
        ((val >> 14) & 0x7f) as u8,
        ((val >> 7) & 0x7f) as u8,
        (val & 0x7f) as u8,
    ]
}

/// Decodes a Serato 32-bit 7-bit-per-byte big-endian integer (`[0x7F; 4]` = unset).
pub fn decode_serato32(b: &[u8; 4]) -> Option<u32> {
    if *b == [0x7f, 0x7f, 0x7f, 0x7f] {
        return None;
    }
    Some(
        ((b[0] as u32 & 0x7f) << 21)
            | ((b[1] as u32 & 0x7f) << 14)
            | ((b[2] as u32 & 0x7f) << 7)
            | (b[3] as u32 & 0x7f),
    )
}

fn default_cue_rgb(index: u8) -> [u8; 3] {
    match index {
        0 => [0xcc, 0x00, 0x00],
        1 => [0xcc, 0x44, 0x00],
        2 => [0xcc, 0x88, 0x00],
        3 => [0x00, 0xcc, 0x00],
        4 => [0x00, 0xcc, 0xcc],
        5 => [0x00, 0x44, 0xcc],
        6 => [0x88, 0x00, 0xcc],
        _ => [0xcc, 0x00, 0x88],
    }
}

fn parse_hex_color(s: &str, fallback_idx: u8) -> [u8; 3] {
    let trimmed = s.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        ) {
            return [r, g, b];
        }
    }
    default_cue_rgb(fallback_idx)
}

fn format_hex_color(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn decode_serato_base64(input: &[u8]) -> Option<Vec<u8>> {
    let mut clean: Vec<u8> = input
        .iter()
        .copied()
        .filter(|&b| !b.is_ascii_whitespace() && b != 0 && b != b'=')
        .collect();
    if clean.is_empty() || clean.len() % 4 == 1 {
        return None;
    }
    let rem = clean.len() % 4;
    if rem > 0 {
        for _ in 0..(4 - rem) {
            clean.push(b'=');
        }
    }
    BASE64_STANDARD.decode(clean).ok()
}

fn encode_serato_base64_lines(raw: &[u8]) -> Vec<u8> {
    let encoded = BASE64_STANDARD.encode(raw);
    let bytes = encoded.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() + bytes.len() / 72 + 1);
    for (idx, chunk) in bytes.chunks(72).enumerate() {
        if idx > 0 {
            out.push(b'\n');
        }
        out.extend_from_slice(chunk);
    }
    out
}

fn parse_markers2_entries(geob_data: &[u8]) -> Vec<RawMarkers2Entry> {
    if geob_data.len() < 3 || geob_data[0] != 0x01 || geob_data[1] != 0x01 {
        return vec![];
    }
    let Some(decoded) = decode_serato_base64(&geob_data[2..]) else {
        return vec![];
    };
    if decoded.len() < 3 || decoded[0] != 0x01 || decoded[1] != 0x01 {
        return vec![];
    }
    let mut entries = Vec::new();
    let mut pos = 2usize;
    while pos < decoded.len() {
        if decoded[pos] == 0x00 {
            break;
        }
        let Some(rel_nul) = decoded[pos..].iter().position(|&b| b == 0x00) else {
            break;
        };
        let entry_type = String::from_utf8_lossy(&decoded[pos..pos + rel_nul]).to_string();
        pos += rel_nul + 1;
        if pos + 4 > decoded.len() {
            break;
        }
        let len = u32::from_be_bytes([decoded[pos], decoded[pos + 1], decoded[pos + 2], decoded[pos + 3]]) as usize;
        pos += 4;
        if pos + len > decoded.len() {
            break;
        }
        entries.push(RawMarkers2Entry {
            entry_type,
            data: decoded[pos..pos + len].to_vec(),
        });
        pos += len;
    }
    entries
}

fn parse_markers2_cue(data: &[u8]) -> Option<HotCuePoint> {
    if data.len() < 13 {
        return None;
    }
    let index = data[1];
    if index >= 8 {
        return None;
    }
    let position_ms = u32::from_be_bytes([data[2], data[3], data[4], data[5]]);
    let rgb = [data[7], data[8], data[9]];
    let name_slice = &data[12..];
    let name_end = name_slice.iter().position(|&b| b == 0x00).unwrap_or(name_slice.len());
    let name = String::from_utf8_lossy(&name_slice[..name_end]).to_string();
    Some(HotCuePoint {
        index,
        position_ms,
        color: format_hex_color(rgb),
        name,
    })
}

fn encode_markers2_cue(cue: &HotCuePoint) -> Vec<u8> {
    let rgb = parse_hex_color(&cue.color, cue.index);
    let clean_name: Vec<u8> = cue.name.as_bytes().iter().copied().filter(|&b| b != 0).collect();
    let mut out = Vec::with_capacity(13 + clean_name.len());
    out.push(0x00);
    out.push(cue.index);
    out.extend_from_slice(&cue.position_ms.to_be_bytes());
    out.push(0x00);
    out.extend_from_slice(&rgb);
    out.push(0x00);
    out.push(0x00);
    out.extend_from_slice(&clean_name);
    out.push(0x00);
    out
}

fn parse_markers2_loop(data: &[u8]) -> Option<SavedLoopPoint> {
    if data.len() < 21 {
        return None;
    }
    let index = data[1];
    if index >= 8 {
        return None;
    }
    let start_ms = u32::from_be_bytes([data[2], data[3], data[4], data[5]]);
    let end_ms = u32::from_be_bytes([data[6], data[7], data[8], data[9]]);
    let rgb = [data[15], data[16], data[17]];
    let locked = data[19] != 0;
    let name_slice = &data[20..];
    let name_end = name_slice.iter().position(|&b| b == 0x00).unwrap_or(name_slice.len());
    let name = String::from_utf8_lossy(&name_slice[..name_end]).to_string();
    Some(SavedLoopPoint {
        index,
        start_ms,
        end_ms,
        color: format_hex_color(rgb),
        locked,
        name,
    })
}

fn encode_markers2_loop(l: &SavedLoopPoint) -> Vec<u8> {
    let rgb = parse_hex_color(&l.color, l.index);
    let clean_name: Vec<u8> = l.name.as_bytes().iter().copied().filter(|&b| b != 0).collect();
    let mut out = Vec::with_capacity(21 + clean_name.len());
    out.push(0x00);
    out.push(l.index);
    out.extend_from_slice(&l.start_ms.to_be_bytes());
    out.extend_from_slice(&l.end_ms.to_be_bytes());
    out.extend_from_slice(&[0xff; 4]);
    out.push(0x00);
    out.extend_from_slice(&rgb);
    out.push(0x00);
    out.push(if l.locked { 0x01 } else { 0x00 });
    out.extend_from_slice(&clean_name);
    out.push(0x00);
    out
}

fn parse_markers2_color(data: &[u8]) -> Option<String> {
    if data.len() < 4 {
        return None;
    }
    Some(format_hex_color([data[1], data[2], data[3]]))
}

fn encode_markers2_color(hex: &str) -> Vec<u8> {
    let rgb = parse_hex_color(hex, 0);
    vec![0x00, rgb[0], rgb[1], rgb[2]]
}

fn parse_markers2_bpmlock(data: &[u8]) -> Option<bool> {
    if data.is_empty() {
        return None;
    }
    Some(data[0] != 0)
}

fn normalize_hot_cues(hot_cues: &[HotCuePoint]) -> Vec<HotCuePoint> {
    let mut by_slot: [Option<HotCuePoint>; 8] = Default::default();
    for c in hot_cues {
        if c.index < 8 {
            by_slot[c.index as usize] = Some(HotCuePoint {
                index: c.index,
                position_ms: c.position_ms,
                color: format_hex_color(parse_hex_color(&c.color, c.index)),
                name: c.name.clone(),
            });
        }
    }
    by_slot.into_iter().flatten().collect()
}

fn normalize_saved_loops(loops: &[SavedLoopPoint]) -> Vec<SavedLoopPoint> {
    let mut by_slot: [Option<SavedLoopPoint>; 8] = Default::default();
    for l in loops {
        if l.index < 8 {
            by_slot[l.index as usize] = Some(SavedLoopPoint {
                index: l.index,
                start_ms: l.start_ms,
                end_ms: l.end_ms,
                color: format_hex_color(parse_hex_color(&l.color, l.index)),
                locked: l.locked,
                name: l.name.clone(),
            });
        }
    }
    by_slot.into_iter().flatten().collect()
}

struct ParsedMarkers2 {
    hot_cues: Vec<HotCuePoint>,
    saved_loops: Vec<SavedLoopPoint>,
    track_color: Option<String>,
    bpm_lock: Option<bool>,
}

fn parse_markers2_all(geob_data: &[u8]) -> ParsedMarkers2 {
    let mut hot_cues = Vec::new();
    let mut saved_loops = Vec::new();
    let mut track_color = None;
    let mut bpm_lock = None;
    for entry in parse_markers2_entries(geob_data) {
        match entry.entry_type.as_str() {
            "CUE" => {
                if let Some(c) = parse_markers2_cue(&entry.data) {
                    hot_cues.push(c);
                }
            }
            "LOOP" => {
                if let Some(l) = parse_markers2_loop(&entry.data) {
                    saved_loops.push(l);
                }
            }
            "COLOR" => {
                track_color = parse_markers2_color(&entry.data);
            }
            "BPMLOCK" => {
                bpm_lock = parse_markers2_bpmlock(&entry.data);
            }
            _ => {}
        }
    }
    hot_cues.sort_by_key(|c| c.index);
    saved_loops.sort_by_key(|l| l.index);
    ParsedMarkers2 {
        hot_cues,
        saved_loops,
        track_color,
        bpm_lock,
    }
}

pub fn parse_markers2_geob(geob_data: &[u8]) -> Vec<HotCuePoint> {
    parse_markers2_all(geob_data).hot_cues
}

pub fn build_markers2_geob_full(
    existing_geob: Option<&[u8]>,
    hot_cues: &[HotCuePoint],
    saved_loops: Option<&[SavedLoopPoint]>,
    track_color: Option<&str>,
    bpm_lock: Option<bool>,
) -> Vec<u8> {
    let existing = existing_geob.map(parse_markers2_entries).unwrap_or_default();
    let cues = normalize_hot_cues(hot_cues);
    let norm_loops = saved_loops.map(normalize_saved_loops);

    let mut out_entries: Vec<RawMarkers2Entry> = Vec::new();

    if let Some(locked) = bpm_lock {
        out_entries.push(RawMarkers2Entry {
            entry_type: "BPMLOCK".to_string(),
            data: vec![if locked { 0x01 } else { 0x00 }],
        });
    } else if let Some(e) = existing.iter().find(|e| e.entry_type == "BPMLOCK") {
        out_entries.push(e.clone());
    }

    if let Some(hex) = track_color {
        out_entries.push(RawMarkers2Entry {
            entry_type: "COLOR".to_string(),
            data: encode_markers2_color(hex),
        });
    } else if let Some(e) = existing.iter().find(|e| e.entry_type == "COLOR") {
        out_entries.push(e.clone());
    }

    for c in &cues {
        out_entries.push(RawMarkers2Entry {
            entry_type: "CUE".to_string(),
            data: encode_markers2_cue(c),
        });
    }

    if let Some(loops) = &norm_loops {
        for l in loops {
            out_entries.push(RawMarkers2Entry {
                entry_type: "LOOP".to_string(),
                data: encode_markers2_loop(l),
            });
        }
    } else {
        for e in &existing {
            if e.entry_type == "LOOP" {
                out_entries.push(e.clone());
            }
        }
    }

    for e in &existing {
        if !matches!(e.entry_type.as_str(), "BPMLOCK" | "COLOR" | "CUE" | "LOOP") {
            out_entries.push(e.clone());
        }
    }

    let mut inner: Vec<u8> = vec![0x01, 0x01];
    for e in out_entries {
        inner.extend_from_slice(e.entry_type.as_bytes());
        inner.push(0x00);
        inner.extend_from_slice(&(e.data.len() as u32).to_be_bytes());
        inner.extend_from_slice(&e.data);
    }

    inner.push(0x00);
    while inner.len() % 3 != 0 {
        inner.push(0x00);
    }

    let mut out = Vec::with_capacity(2 + inner.len() * 4 / 3 + 16);
    out.push(0x01);
    out.push(0x01);
    out.extend_from_slice(&encode_serato_base64_lines(&inner));
    out
}

pub fn build_markers2_geob(existing_geob: Option<&[u8]>, hot_cues: &[HotCuePoint]) -> Vec<u8> {
    build_markers2_geob_full(existing_geob, hot_cues, None, None, None)
}

struct ParsedMarkersV1 {
    hot_cues: Vec<HotCuePoint>,
    saved_loops: Vec<SavedLoopPoint>,
    track_color: Option<String>,
}

fn parse_markers_v1_all(geob_data: &[u8]) -> ParsedMarkersV1 {
    let mut out = ParsedMarkersV1 {
        hot_cues: Vec::new(),
        saved_loops: Vec::new(),
        track_color: None,
    };
    if geob_data.len() < 10 || geob_data[0] != 0x02 || geob_data[1] != 0x05 {
        return out;
    }
    let count = u32::from_be_bytes([geob_data[2], geob_data[3], geob_data[4], geob_data[5]]) as usize;
    if count > 64 || geob_data.len() < 6 + count * 22 {
        return out;
    }
    for idx in 0..count {
        let base = 6 + idx * 22;
        let entry = &geob_data[base..base + 22];
        if idx < 5 && entry[20] == 0x01 && entry[0] == 0x00 {
            let pos_bytes: [u8; 4] = [entry[1], entry[2], entry[3], entry[4]];
            if let Some(position_ms) = decode_serato32(&pos_bytes) {
                let col_bytes: [u8; 4] = [entry[16], entry[17], entry[18], entry[19]];
                let rgb = match decode_serato32(&col_bytes) {
                    Some(c) => [((c >> 16) & 0xff) as u8, ((c >> 8) & 0xff) as u8, (c & 0xff) as u8],
                    None => default_cue_rgb(idx as u8),
                };
                out.hot_cues.push(HotCuePoint {
                    index: idx as u8,
                    position_ms,
                    color: format_hex_color(rgb),
                    name: String::new(),
                });
            }
        } else if (5..13).contains(&idx) && entry[20] == 0x03 && entry[0] == 0x00 && entry[5] == 0x00 {
            let start_bytes: [u8; 4] = [entry[1], entry[2], entry[3], entry[4]];
            let end_bytes: [u8; 4] = [entry[6], entry[7], entry[8], entry[9]];
            if let (Some(start_ms), Some(end_ms)) = (decode_serato32(&start_bytes), decode_serato32(&end_bytes)) {
                let loop_idx = (idx - 5) as u8;
                let col_bytes: [u8; 4] = [entry[16], entry[17], entry[18], entry[19]];
                let rgb = match decode_serato32(&col_bytes) {
                    Some(c) => [((c >> 16) & 0xff) as u8, ((c >> 8) & 0xff) as u8, (c & 0xff) as u8],
                    None => default_cue_rgb(loop_idx),
                };
                out.saved_loops.push(SavedLoopPoint {
                    index: loop_idx,
                    start_ms,
                    end_ms,
                    color: format_hex_color(rgb),
                    locked: entry[21] != 0,
                    name: String::new(),
                });
            }
        }
    }
    let tail = 6 + count * 22;
    if geob_data.len() >= tail + 4 {
        let col_bytes: [u8; 4] = [
            geob_data[tail],
            geob_data[tail + 1],
            geob_data[tail + 2],
            geob_data[tail + 3],
        ];
        if let Some(c) = decode_serato32(&col_bytes) {
            out.track_color = Some(format_hex_color([
                ((c >> 16) & 0xff) as u8,
                ((c >> 8) & 0xff) as u8,
                (c & 0xff) as u8,
            ]));
        }
    }
    out
}

pub fn parse_markers_v1_geob(geob_data: &[u8]) -> Vec<HotCuePoint> {
    parse_markers_v1_all(geob_data).hot_cues
}

fn write_markers_v1_empty_slot(slot: &mut [u8]) {
    slot[0] = 0x7f;
    slot[1..5].copy_from_slice(&[0x7f; 4]);
    slot[5] = 0x7f;
    slot[6..10].copy_from_slice(&[0x7f; 4]);
    slot[10..16].copy_from_slice(&[0x00, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f]);
    slot[16..20].copy_from_slice(&[0x00; 4]);
    slot[20] = 0x00;
    slot[21] = 0x00;
}

fn write_markers_v1_cue_slot(slot: &mut [u8], cue: Option<&HotCuePoint>) {
    if let Some(c) = cue {
        let rgb = parse_hex_color(&c.color, c.index);
        let color_u32 = ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32);
        slot[0] = 0x00;
        slot[1..5].copy_from_slice(&encode_serato32(c.position_ms));
        slot[5] = 0x7f;
        slot[6..10].copy_from_slice(&[0x7f; 4]);
        slot[10..16].copy_from_slice(&[0x00, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f]);
        slot[16..20].copy_from_slice(&encode_serato32(color_u32));
        slot[20] = 0x01;
        slot[21] = 0x00;
    } else {
        write_markers_v1_empty_slot(slot);
    }
}

fn write_markers_v1_loop_slot(slot: &mut [u8], lp: Option<&SavedLoopPoint>) {
    if let Some(l) = lp {
        let rgb = parse_hex_color(&l.color, l.index);
        let color_u32 = ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32);
        slot[0] = 0x00;
        slot[1..5].copy_from_slice(&encode_serato32(l.start_ms));
        slot[5] = 0x00;
        slot[6..10].copy_from_slice(&encode_serato32(l.end_ms));
        slot[10..16].copy_from_slice(&[0x00, 0x7f, 0x7f, 0x7f, 0x7f, 0x7f]);
        slot[16..20].copy_from_slice(&encode_serato32(color_u32));
        slot[20] = 0x03;
        slot[21] = if l.locked { 0x01 } else { 0x00 };
    } else {
        write_markers_v1_empty_slot(slot);
    }
}

pub fn build_markers_v1_geob_full(
    existing_geob: Option<&[u8]>,
    hot_cues: &[HotCuePoint],
    saved_loops: Option<&[SavedLoopPoint]>,
    track_color: Option<&str>,
) -> Vec<u8> {
    let valid_existing = existing_geob.and_then(|raw| {
        if raw.len() >= 6 + 5 * 22 + 4 && raw[0] == 0x02 && raw[1] == 0x05 {
            let count = u32::from_be_bytes([raw[2], raw[3], raw[4], raw[5]]) as usize;
            if (5..=64).contains(&count) && raw.len() >= 6 + count * 22 + 4 {
                return Some((count, raw.to_vec()));
            }
        }
        None
    });

    let (count, mut buf) = match valid_existing {
        Some((c, b)) => (c, b),
        None => {
            let count: usize = 14;
            let mut b = vec![0u8; 6 + count * 22 + 4];
            b[0] = 0x02;
            b[1] = 0x05;
            b[2..6].copy_from_slice(&(count as u32).to_be_bytes());
            for i in 0..count {
                let off = 6 + i * 22;
                write_markers_v1_empty_slot(&mut b[off..off + 22]);
            }
            let tail = 6 + count * 22;
            b[tail..tail + 4].copy_from_slice(&encode_serato32(0x00ff_ffff));
            (count, b)
        }
    };

    let cues = normalize_hot_cues(hot_cues);
    for idx in 0..5usize {
        let off = 6 + idx * 22;
        let found = cues.iter().find(|c| c.index as usize == idx);
        write_markers_v1_cue_slot(&mut buf[off..off + 22], found);
    }

    if let Some(loops) = saved_loops {
        let norm_loops = normalize_saved_loops(loops);
        for idx in 5..count.min(13) {
            let off = 6 + idx * 22;
            let loop_idx = (idx - 5) as u8;
            let found = norm_loops.iter().find(|l| l.index == loop_idx);
            write_markers_v1_loop_slot(&mut buf[off..off + 22], found);
        }
    }

    if let Some(hex) = track_color {
        let rgb = parse_hex_color(hex, 0);
        let color_u32 = ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32);
        let tail = 6 + count * 22;
        buf[tail..tail + 4].copy_from_slice(&encode_serato32(color_u32));
    }

    buf
}

pub fn build_markers_v1_geob(existing_geob: Option<&[u8]>, hot_cues: &[HotCuePoint]) -> Vec<u8> {
    build_markers_v1_geob_full(existing_geob, hot_cues, None, None)
}

pub fn parse_beatgrid_geob(geob_data: &[u8]) -> Option<SeratoBeatGrid> {
    if geob_data.len() < 14 || geob_data[0] != 0x01 || geob_data[1] != 0x00 {
        return None;
    }
    let count = u32::from_be_bytes([geob_data[2], geob_data[3], geob_data[4], geob_data[5]]) as usize;
    if count == 0 || count > 4096 || geob_data.len() < 6 + count * 8 {
        return None;
    }
    let mut non_terminal = Vec::with_capacity(count.saturating_sub(1));
    for i in 0..(count - 1) {
        let off = 6 + i * 8;
        let position_sec = f32::from_be_bytes([
            geob_data[off],
            geob_data[off + 1],
            geob_data[off + 2],
            geob_data[off + 3],
        ]);
        let beats_till_next = u32::from_be_bytes([
            geob_data[off + 4],
            geob_data[off + 5],
            geob_data[off + 6],
            geob_data[off + 7],
        ]);
        if !position_sec.is_finite() {
            return None;
        }
        non_terminal.push(BeatGridNonTerminalMarker {
            position_sec,
            beats_till_next,
        });
    }
    let term_off = 6 + (count - 1) * 8;
    let position_sec = f32::from_be_bytes([
        geob_data[term_off],
        geob_data[term_off + 1],
        geob_data[term_off + 2],
        geob_data[term_off + 3],
    ]);
    let bpm = f32::from_be_bytes([
        geob_data[term_off + 4],
        geob_data[term_off + 5],
        geob_data[term_off + 6],
        geob_data[term_off + 7],
    ]);
    if !position_sec.is_finite() || !bpm.is_finite() || bpm <= 0.0 {
        return None;
    }
    Some(SeratoBeatGrid {
        non_terminal,
        terminal: BeatGridTerminalMarker { position_sec, bpm },
    })
}

pub fn build_beatgrid_geob(bg: &SeratoBeatGrid, existing_footer: Option<u8>) -> Vec<u8> {
    let count = bg.non_terminal.len() + 1;
    let mut out = Vec::with_capacity(7 + count * 8);
    out.push(0x01);
    out.push(0x00);
    out.extend_from_slice(&(count as u32).to_be_bytes());
    for m in &bg.non_terminal {
        out.extend_from_slice(&m.position_sec.to_be_bytes());
        out.extend_from_slice(&m.beats_till_next.to_be_bytes());
    }
    out.extend_from_slice(&bg.terminal.position_sec.to_be_bytes());
    out.extend_from_slice(&bg.terminal.bpm.to_be_bytes());
    out.push(existing_footer.unwrap_or(0x00));
    out
}

pub fn parse_autotags_geob(geob_data: &[u8]) -> Option<SeratoAutotags> {
    if geob_data.len() < 3 || geob_data[0] != 0x01 || geob_data[1] != 0x01 {
        return None;
    }
    let parts: Vec<Option<f64>> = geob_data[2..]
        .split(|&b| b == 0x00)
        .take(3)
        .map(|s| std::str::from_utf8(s).ok().and_then(|v| v.trim().parse::<f64>().ok()))
        .collect();
    if parts.is_empty() {
        return None;
    }
    let at = SeratoAutotags {
        bpm: parts.first().copied().flatten(),
        auto_gain_db: parts.get(1).copied().flatten(),
        gain_db: parts.get(2).copied().flatten(),
    };
    if at.bpm.is_none() && at.auto_gain_db.is_none() && at.gain_db.is_none() {
        return None;
    }
    Some(at)
}

pub fn build_autotags_geob(at: &SeratoAutotags) -> Vec<u8> {
    let mut out = vec![0x01, 0x01];
    if let Some(bpm) = at.bpm {
        out.extend_from_slice(format!("{bpm:.2}").as_bytes());
    }
    out.push(0x00);
    if let Some(ag) = at.auto_gain_db {
        out.extend_from_slice(format!("{ag:.3}").as_bytes());
    }
    out.push(0x00);
    if let Some(g) = at.gain_db {
        out.extend_from_slice(format!("{g:.3}").as_bytes());
    }
    out.push(0x00);
    out
}

fn wrap_serato_tag_base64(desc: &str, geob_data: &[u8]) -> String {
    let mut raw = Vec::with_capacity(28 + desc.len() + geob_data.len());
    raw.extend_from_slice(b"application/octet-stream\0\0");
    raw.extend_from_slice(desc.as_bytes());
    raw.push(0x00);
    raw.extend_from_slice(geob_data);
    let b64 = encode_serato_base64_lines(&raw);
    String::from_utf8_lossy(&b64).to_string()
}

fn unwrap_serato_tag_base64(value: &str) -> Option<Vec<u8>> {
    let decoded = decode_serato_base64(value.as_bytes())?;
    let mut pos = 0usize;
    for _ in 0..3 {
        let rel = decoded[pos..].iter().position(|&b| b == 0x00)?;
        pos += rel + 1;
    }
    Some(decoded[pos..].to_vec())
}

fn combine_read_cues(
    main_cue_ms: Option<u32>,
    v2_geob: Option<&[u8]>,
    v1_geob: Option<&[u8]>,
    bg_geob: Option<&[u8]>,
    at_geob: Option<&[u8]>,
) -> TrackCueData {
    let p2 = v2_geob.map(parse_markers2_all);
    let p1 = v1_geob.map(parse_markers_v1_all);

    let hot_cues = match (&p2, &p1) {
        (Some(v2), _) if !v2.hot_cues.is_empty() => v2.hot_cues.clone(),
        (_, Some(v1)) if !v1.hot_cues.is_empty() => v1.hot_cues.clone(),
        _ => Vec::new(),
    };
    let loops = match (&p2, &p1) {
        (Some(v2), _) if !v2.saved_loops.is_empty() => Some(v2.saved_loops.clone()),
        (_, Some(v1)) if !v1.saved_loops.is_empty() => Some(v1.saved_loops.clone()),
        _ => None,
    };
    let track_color = p2
        .as_ref()
        .and_then(|v| v.track_color.clone())
        .or_else(|| p1.as_ref().and_then(|v| v.track_color.clone()));
    let bpm_lock = p2.as_ref().and_then(|v| v.bpm_lock);

    let beatgrid = bg_geob.and_then(parse_beatgrid_geob);
    let autotags = at_geob.and_then(parse_autotags_geob);

    let has_cue_tags = main_cue_ms.is_some() || v2_geob.is_some() || v1_geob.is_some();
    let has_embedded = has_cue_tags || beatgrid.is_some() || autotags.is_some();

    TrackCueData {
        main_cue_ms,
        hot_cues,
        has_embedded,
        has_cue_tags,
        saved_loops: loops,
        track_color,
        bpm_lock,
        beatgrid,
        autotags,
    }
}

fn should_write_markers(data: &TrackCueData, existing_v2: bool, existing_v1: bool) -> bool {
    !data.hot_cues.is_empty()
        || data.saved_loops.as_ref().is_some_and(|l| !l.is_empty())
        || data.track_color.is_some()
        || data.bpm_lock.is_some()
        || existing_v2
        || existing_v1
}

fn load_id3_tag_for_read(path: &Path, ext: &str) -> Result<Option<Id3Tag>, Error> {
    if ext == "wav" {
        return Ok(Some(crate::wav::read_wav(path)?));
    }
    match Id3Tag::read_from_path(path) {
        Ok(tag) => Ok(Some(tag)),
        Err(e) if matches!(e.kind, id3::ErrorKind::NoTag) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn save_id3_tag(path: &Path, ext: &str, tag: Id3Tag, version: Version) -> Result<(), Error> {
    if ext == "mp3" {
        Encoder::new()
            .version(version)
            .padding(2048)
            .write_to_path(&tag, path)?;
    } else if ext == "wav" {
        crate::wav::write_wav(path, tag, version)?;
    } else {
        tag.write_to_path(path, version)?;
    }
    Ok(())
}

fn set_id3_geob(tag: &mut Id3Tag, desc: &str, data: Vec<u8>) {
    tag.remove_encapsulated_object(Some(desc), None, None, None);
    tag.add_frame(
        Frame::with_content(
            "GEOB",
            Content::EncapsulatedObject(EncapsulatedObject {
                mime_type: "application/octet-stream".to_string(),
                filename: String::new(),
                description: desc.to_string(),
                data,
            }),
        )
        .set_encoding(Some(Encoding::Latin1)),
    );
}

fn read_id3_cues(path: &Path, ext: &str) -> Result<TrackCueData, Error> {
    let Some(tag) = load_id3_tag_for_read(path, ext)? else {
        return Ok(TrackCueData::default());
    };
    let main_cue_ms = tag
        .extended_texts()
        .find(|t| t.description == WAXLAB_CUE_KEY)
        .and_then(|t| t.value.trim().parse::<u32>().ok());
    let find_geob = |desc: &str| {
        tag.encapsulated_objects()
            .find(|g| g.description == desc)
            .map(|g| g.data.as_slice())
    };
    Ok(combine_read_cues(
        main_cue_ms,
        find_geob(SERATO_MARKERS_V2_DESC),
        find_geob(SERATO_MARKERS_V1_DESC),
        find_geob(SERATO_BEATGRID_DESC),
        find_geob(SERATO_AUTOTAGS_DESC),
    ))
}

fn write_id3_cues(path: &Path, ext: &str, data: &TrackCueData) -> Result<(), Error> {
    let loaded = load_id3_tag_for_read(path, ext)?;
    let version = loaded.as_ref().map(|t| t.version()).unwrap_or(Version::Id3v24);
    let mut tag = loaded.unwrap_or_else(Id3Tag::new);

    tag.remove_extended_text(Some(WAXLAB_CUE_KEY), None);
    if let Some(ms) = data.main_cue_ms {
        tag.add_frame(ExtendedText {
            description: WAXLAB_CUE_KEY.to_string(),
            value: ms.to_string(),
        });
    }

    let get_geob = |t: &Id3Tag, desc: &str| {
        t.encapsulated_objects()
            .find(|g| g.description == desc)
            .map(|g| g.data.clone())
    };
    let existing_v2 = get_geob(&tag, SERATO_MARKERS_V2_DESC);
    let existing_v1 = get_geob(&tag, SERATO_MARKERS_V1_DESC);

    let cues = normalize_hot_cues(&data.hot_cues);
    if should_write_markers(data, existing_v2.is_some(), existing_v1.is_some()) {
        let new_v2 = build_markers2_geob_full(
            existing_v2.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
            data.bpm_lock,
        );
        set_id3_geob(&mut tag, SERATO_MARKERS_V2_DESC, new_v2);

        let new_v1 = build_markers_v1_geob_full(
            existing_v1.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
        );
        set_id3_geob(&mut tag, SERATO_MARKERS_V1_DESC, new_v1);
    }

    if let Some(bg) = &data.beatgrid {
        let existing_footer = get_geob(&tag, SERATO_BEATGRID_DESC).and_then(|raw| raw.last().copied());
        let new_bg = build_beatgrid_geob(bg, existing_footer);
        set_id3_geob(&mut tag, SERATO_BEATGRID_DESC, new_bg);
    }

    if let Some(at) = &data.autotags {
        let new_at = build_autotags_geob(at);
        set_id3_geob(&mut tag, SERATO_AUTOTAGS_DESC, new_at);
    }

    save_id3_tag(path, ext, tag, version)
}

fn open_flac_tag(path: &Path) -> Result<metaflac::Tag, Error> {
    let mut file = BufReader::new(File::open(path)?);
    let mut header = [0u8; 4];
    file.read_exact(&mut header)?;
    if &header[0..3] == b"ID3" {
        return Err(anyhow!("FLAC with ID3 header not supported"));
    }
    if &header != b"fLaC" {
        return Err(anyhow!("Not a valid FLAC file"));
    }
    file.seek(SeekFrom::Start(0))?;
    Ok(metaflac::Tag::read_from(&mut file)?)
}

fn read_flac_cues(path: &Path) -> Result<TrackCueData, Error> {
    let tag = open_flac_tag(path)?;
    let main_cue_ms = tag
        .get_vorbis(WAXLAB_CUE_KEY)
        .and_then(|mut it| it.next())
        .and_then(|v| v.trim().parse::<u32>().ok());
    let get_raw = |k: &str| {
        tag.get_vorbis(k)
            .and_then(|mut it| it.next())
            .and_then(unwrap_serato_tag_base64)
    };
    Ok(combine_read_cues(
        main_cue_ms,
        get_raw(FLAC_SERATO_MARKERS_V2).as_deref(),
        get_raw(FLAC_SERATO_MARKERS_V1).as_deref(),
        get_raw(FLAC_SERATO_BEATGRID).as_deref(),
        get_raw(FLAC_SERATO_AUTOTAGS).as_deref(),
    ))
}

fn write_flac_cues(path: &Path, data: &TrackCueData) -> Result<(), Error> {
    let mut tag = open_flac_tag(path)?;
    match data.main_cue_ms {
        Some(ms) => tag.set_vorbis(WAXLAB_CUE_KEY, vec![ms.to_string()]),
        None => tag.remove_vorbis(WAXLAB_CUE_KEY),
    }

    let get_raw = |t: &metaflac::Tag, k: &str| {
        t.get_vorbis(k)
            .and_then(|mut it| it.next())
            .and_then(unwrap_serato_tag_base64)
    };
    let existing_v2 = get_raw(&tag, FLAC_SERATO_MARKERS_V2);
    let existing_v1 = get_raw(&tag, FLAC_SERATO_MARKERS_V1);

    let cues = normalize_hot_cues(&data.hot_cues);
    if should_write_markers(data, existing_v2.is_some(), existing_v1.is_some()) {
        let new_v2 = build_markers2_geob_full(
            existing_v2.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
            data.bpm_lock,
        );
        tag.set_vorbis(
            FLAC_SERATO_MARKERS_V2,
            vec![wrap_serato_tag_base64(SERATO_MARKERS_V2_DESC, &new_v2)],
        );
        let new_v1 = build_markers_v1_geob_full(
            existing_v1.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
        );
        tag.set_vorbis(
            FLAC_SERATO_MARKERS_V1,
            vec![wrap_serato_tag_base64(SERATO_MARKERS_V1_DESC, &new_v1)],
        );
    }

    if let Some(bg) = &data.beatgrid {
        let existing_footer = get_raw(&tag, FLAC_SERATO_BEATGRID).and_then(|raw| raw.last().copied());
        let new_bg = build_beatgrid_geob(bg, existing_footer);
        tag.set_vorbis(
            FLAC_SERATO_BEATGRID,
            vec![wrap_serato_tag_base64(SERATO_BEATGRID_DESC, &new_bg)],
        );
    }

    if let Some(at) = &data.autotags {
        let new_at = build_autotags_geob(at);
        tag.set_vorbis(
            FLAC_SERATO_AUTOTAGS,
            vec![wrap_serato_tag_base64(SERATO_AUTOTAGS_DESC, &new_at)],
        );
    }

    tag.write_to_path(path)?;
    Ok(())
}

fn mp4_text_of(tag: &Mp4Tag, ident: &DataIdent) -> Option<String> {
    tag.data_of(ident).find_map(|d| match d {
        Mp4Data::Utf8(s) | Mp4Data::Utf16(s) => Some(s.clone()),
        _ => None,
    })
}

fn read_mp4_cues(path: &Path) -> Result<TrackCueData, Error> {
    let tag = Mp4Tag::read_from_path(path)?;
    let cue_ident = DataIdent::freeform("com.waxlab.dj", "CUE");
    let v2_ident = DataIdent::freeform("com.serato.dj", "markersv2");
    let v1_ident = DataIdent::freeform("com.serato.dj", "markers");
    let bg_ident = DataIdent::freeform("com.serato.dj", "beatgrid");
    let at_ident = DataIdent::freeform("com.serato.dj", "autotags");

    let main_cue_ms = mp4_text_of(&tag, &cue_ident).and_then(|v| v.trim().parse::<u32>().ok());
    let get_raw = |id: &DataIdent| mp4_text_of(&tag, id).and_then(|s| unwrap_serato_tag_base64(&s));
    Ok(combine_read_cues(
        main_cue_ms,
        get_raw(&v2_ident).as_deref(),
        get_raw(&v1_ident).as_deref(),
        get_raw(&bg_ident).as_deref(),
        get_raw(&at_ident).as_deref(),
    ))
}

fn write_mp4_cues(path: &Path, data: &TrackCueData) -> Result<(), Error> {
    let mut tag = Mp4Tag::read_from_path(path)?;
    let cue_ident = DataIdent::freeform("com.waxlab.dj", "CUE");
    let v2_ident = DataIdent::freeform("com.serato.dj", "markersv2");
    let v1_ident = DataIdent::freeform("com.serato.dj", "markers");
    let bg_ident = DataIdent::freeform("com.serato.dj", "beatgrid");
    let at_ident = DataIdent::freeform("com.serato.dj", "autotags");

    tag.remove_data_of(&cue_ident);
    if let Some(ms) = data.main_cue_ms {
        tag.set_data(cue_ident, Mp4Data::Utf8(ms.to_string()));
    }

    let get_raw = |t: &Mp4Tag, id: &DataIdent| mp4_text_of(t, id).and_then(|s| unwrap_serato_tag_base64(&s));
    let existing_v2 = get_raw(&tag, &v2_ident);
    let existing_v1 = get_raw(&tag, &v1_ident);

    let cues = normalize_hot_cues(&data.hot_cues);
    if should_write_markers(data, existing_v2.is_some(), existing_v1.is_some()) {
        let new_v2 = build_markers2_geob_full(
            existing_v2.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
            data.bpm_lock,
        );
        tag.set_data(
            v2_ident,
            Mp4Data::Utf8(wrap_serato_tag_base64(SERATO_MARKERS_V2_DESC, &new_v2)),
        );
        let new_v1 = build_markers_v1_geob_full(
            existing_v1.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
        );
        tag.set_data(
            v1_ident,
            Mp4Data::Utf8(wrap_serato_tag_base64(SERATO_MARKERS_V1_DESC, &new_v1)),
        );
    }

    if let Some(bg) = &data.beatgrid {
        let existing_footer = get_raw(&tag, &bg_ident).and_then(|raw| raw.last().copied());
        let new_bg = build_beatgrid_geob(bg, existing_footer);
        tag.set_data(
            bg_ident,
            Mp4Data::Utf8(wrap_serato_tag_base64(SERATO_BEATGRID_DESC, &new_bg)),
        );
    }

    if let Some(at) = &data.autotags {
        let new_at = build_autotags_geob(at);
        tag.set_data(
            at_ident,
            Mp4Data::Utf8(wrap_serato_tag_base64(SERATO_AUTOTAGS_DESC, &new_at)),
        );
    }

    tag.write_to_path(path)?;
    Ok(())
}

fn read_vorbis_cues(path: &Path) -> Result<TrackCueData, Error> {
    let file = lofty::read_from_path(path)?;
    let Some(tag) = file.tag(TagType::VorbisComments) else {
        return Ok(TrackCueData::default());
    };
    let vorbis: VorbisComments = tag.to_owned().into();
    let main_cue_ms = vorbis.get(WAXLAB_CUE_KEY).and_then(|v| v.trim().parse::<u32>().ok());
    let get_raw = |k: &str| vorbis.get(k).and_then(unwrap_serato_tag_base64);
    Ok(combine_read_cues(
        main_cue_ms,
        get_raw(FLAC_SERATO_MARKERS_V2).as_deref(),
        get_raw(FLAC_SERATO_MARKERS_V1).as_deref(),
        get_raw(FLAC_SERATO_BEATGRID).as_deref(),
        get_raw(FLAC_SERATO_AUTOTAGS).as_deref(),
    ))
}

fn set_vorbis_key(vorbis: &mut VorbisComments, key: &str, value: String) {
    vorbis.remove(key).for_each(|_| {});
    vorbis.insert(key.to_string(), value);
}

fn write_vorbis_cues(path: &Path, data: &TrackCueData) -> Result<(), Error> {
    let mut file = lofty::read_from_path(path)?;
    let mut vorbis: VorbisComments = file
        .tag(TagType::VorbisComments)
        .map(|t| t.to_owned().into())
        .unwrap_or_default();

    vorbis.remove(WAXLAB_CUE_KEY).for_each(|_| {});
    if let Some(ms) = data.main_cue_ms {
        vorbis.insert(WAXLAB_CUE_KEY.to_string(), ms.to_string());
    }

    let existing_v2 = vorbis.get(FLAC_SERATO_MARKERS_V2).and_then(unwrap_serato_tag_base64);
    let existing_v1 = vorbis.get(FLAC_SERATO_MARKERS_V1).and_then(unwrap_serato_tag_base64);

    let cues = normalize_hot_cues(&data.hot_cues);
    if should_write_markers(data, existing_v2.is_some(), existing_v1.is_some()) {
        let new_v2 = build_markers2_geob_full(
            existing_v2.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
            data.bpm_lock,
        );
        set_vorbis_key(
            &mut vorbis,
            FLAC_SERATO_MARKERS_V2,
            wrap_serato_tag_base64(SERATO_MARKERS_V2_DESC, &new_v2),
        );
        let new_v1 = build_markers_v1_geob_full(
            existing_v1.as_deref(),
            &cues,
            data.saved_loops.as_deref(),
            data.track_color.as_deref(),
        );
        set_vorbis_key(
            &mut vorbis,
            FLAC_SERATO_MARKERS_V1,
            wrap_serato_tag_base64(SERATO_MARKERS_V1_DESC, &new_v1),
        );
    }

    if let Some(bg) = &data.beatgrid {
        let existing_footer = vorbis
            .get(FLAC_SERATO_BEATGRID)
            .and_then(unwrap_serato_tag_base64)
            .and_then(|raw| raw.last().copied());
        let new_bg = build_beatgrid_geob(bg, existing_footer);
        set_vorbis_key(
            &mut vorbis,
            FLAC_SERATO_BEATGRID,
            wrap_serato_tag_base64(SERATO_BEATGRID_DESC, &new_bg),
        );
    }

    if let Some(at) = &data.autotags {
        let new_at = build_autotags_geob(at);
        set_vorbis_key(
            &mut vorbis,
            FLAC_SERATO_AUTOTAGS,
            wrap_serato_tag_base64(SERATO_AUTOTAGS_DESC, &new_at),
        );
    }

    file.remove(TagType::VorbisComments);
    file.insert_tag(vorbis.into());
    file.save_to_path(path, WriteOptions::default())?;
    Ok(())
}

/// Reads embedded Serato performance metadata (`Serato Markers2`, `Serato Markers_`, `Serato BeatGrid`, `Serato Autotags`) and WaxLab Main CUE from an audio file.
pub fn read_track_cues(path: impl AsRef<Path>) -> Result<TrackCueData, Error> {
    let path = path.as_ref();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp3" | "aif" | "aiff" | "wav" => read_id3_cues(path, &ext),
        "flac" => read_flac_cues(path),
        "m4a" | "mp4" => read_mp4_cues(path),
        "ogg" | "opus" | "oga" | "spx" => read_vorbis_cues(path),
        _ => Err(anyhow!("Unsupported format for cue tags: {ext}")),
    }
}

/// Writes embedded Serato performance metadata and WaxLab Main CUE into an audio file without disturbing other metadata.
pub fn write_track_cues(path: impl AsRef<Path>, data: &TrackCueData) -> Result<(), Error> {
    let path = path.as_ref();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp3" | "aif" | "aiff" | "wav" | "flac" | "m4a" | "mp4" | "ogg" | "opus" | "oga" | "spx" => {}
        _ => return Err(anyhow!("Unsupported format for cue tags: {ext}")),
    }
    crate::safe_rewrite(path, |tmp| match ext.as_str() {
        "mp3" | "aif" | "aiff" | "wav" => write_id3_cues(tmp, &ext, data),
        "flac" => write_flac_cues(tmp, data),
        "m4a" | "mp4" => write_mp4_cues(tmp, data),
        _ => write_vorbis_cues(tmp, data),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serato32_roundtrip() {
        for &v in &[0u32, 1234, 15_432, 0x00cc_0000, 0x00ff_ffff, 0x0fff_fffe] {
            let enc = encode_serato32(v);
            assert!(enc.iter().all(|&b| b < 0x80));
            assert_eq!(decode_serato32(&enc), Some(v));
        }
        assert_eq!(decode_serato32(&[0x7f, 0x7f, 0x7f, 0x7f]), None);
    }

    #[test]
    fn markers2_roundtrip_preserves_other_entries() {
        let old_cue = HotCuePoint {
            index: 0,
            position_ms: 1000,
            color: "#ff0000".to_string(),
            name: "Old".to_string(),
        };
        let mut inner = vec![0x01, 0x01];
        inner.extend_from_slice(b"BPMLOCK\0");
        inner.extend_from_slice(&1u32.to_be_bytes());
        inner.push(0x01);
        inner.extend_from_slice(b"COLOR\0");
        inner.extend_from_slice(&4u32.to_be_bytes());
        inner.extend_from_slice(&[0x00, 0x99, 0x33, 0xff]);
        let payload = encode_markers2_cue(&old_cue);
        inner.extend_from_slice(b"CUE\0");
        inner.extend_from_slice(&(payload.len() as u32).to_be_bytes());
        inner.extend_from_slice(&payload);
        inner.extend_from_slice(b"FLIP\0");
        inner.extend_from_slice(&2u32.to_be_bytes());
        inner.extend_from_slice(&[0xaa, 0xbb]);
        inner.push(0x00);
        while inner.len() % 3 != 0 {
            inner.push(0x00);
        }
        let mut seed_geob = vec![0x01, 0x01];
        seed_geob.extend_from_slice(&encode_serato_base64_lines(&inner));

        let new_cues = vec![
            HotCuePoint {
                index: 2,
                position_ms: 45_678,
                color: "#eab308".to_string(),
                name: "Drop".to_string(),
            },
            HotCuePoint {
                index: 0,
                position_ms: 12_345,
                color: "#ef4444".to_string(),
                name: "Intro".to_string(),
            },
        ];
        let new_loops = vec![SavedLoopPoint {
            index: 0,
            start_ms: 8_000,
            end_ms: 16_000,
            color: "#06b6d4".to_string(),
            locked: true,
            name: "IntroLoop".to_string(),
        }];

        let updated = build_markers2_geob_full(Some(&seed_geob), &new_cues, Some(&new_loops), None, None);
        assert_eq!(&updated[0..2], &[0x01, 0x01]);
        assert!(!updated[2..].contains(&b'='));

        let entries = parse_markers2_entries(&updated);
        assert!(entries
            .iter()
            .any(|e| e.entry_type == "FLIP" && e.data == vec![0xaa, 0xbb]));

        let parsed = parse_markers2_all(&updated);
        assert_eq!(parsed.bpm_lock, Some(true));
        assert_eq!(parsed.track_color.as_deref(), Some("#9933ff"));
        assert_eq!(parsed.hot_cues.len(), 2);
        assert_eq!(parsed.hot_cues[0].index, 0);
        assert_eq!(parsed.hot_cues[0].position_ms, 12_345);
        assert_eq!(parsed.hot_cues[1].index, 2);
        assert_eq!(parsed.saved_loops.len(), 1);
        assert_eq!(parsed.saved_loops[0].start_ms, 8_000);
        assert_eq!(parsed.saved_loops[0].end_ms, 16_000);
        assert!(parsed.saved_loops[0].locked);
        assert_eq!(parsed.saved_loops[0].name, "IntroLoop");
    }

    #[test]
    fn markers_v1_roundtrip_preserves_and_updates_loops_and_color() {
        let loops = vec![SavedLoopPoint {
            index: 1,
            start_ms: 30_000,
            end_ms: 38_000,
            color: "#22c55e".to_string(),
            locked: true,
            name: String::new(),
        }];
        let cues = vec![HotCuePoint {
            index: 1,
            position_ms: 98_765,
            color: "#f97316".to_string(),
            name: String::new(),
        }];
        let updated = build_markers_v1_geob_full(None, &cues, Some(&loops), Some("#123456"));
        let parsed = parse_markers_v1_all(&updated);
        assert_eq!(parsed.track_color.as_deref(), Some("#123456"));
        assert_eq!(parsed.hot_cues.len(), 1);
        assert_eq!(parsed.hot_cues[0].position_ms, 98_765);
        assert_eq!(parsed.saved_loops.len(), 1);
        assert_eq!(parsed.saved_loops[0].index, 1);
        assert_eq!(parsed.saved_loops[0].start_ms, 30_000);
        assert_eq!(parsed.saved_loops[0].end_ms, 38_000);
        assert!(parsed.saved_loops[0].locked);
    }

    #[test]
    fn beatgrid_and_autotags_roundtrip() {
        let bg = SeratoBeatGrid {
            non_terminal: vec![BeatGridNonTerminalMarker {
                position_sec: 1.25,
                beats_till_next: 32,
            }],
            terminal: BeatGridTerminalMarker {
                position_sec: 16.5,
                bpm: 128.0,
            },
        };
        let encoded_bg = build_beatgrid_geob(&bg, Some(0x01));
        let parsed_bg = parse_beatgrid_geob(&encoded_bg).unwrap();
        assert_eq!(parsed_bg, bg);
        assert_eq!(encoded_bg.last().copied(), Some(0x01));

        let at = SeratoAutotags {
            bpm: Some(126.5),
            auto_gain_db: Some(-3.25),
            gain_db: Some(1.5),
        };
        let encoded_at = build_autotags_geob(&at);
        let parsed_at = parse_autotags_geob(&encoded_at).unwrap();
        assert_eq!(parsed_at.bpm, Some(126.5));
        assert_eq!(parsed_at.auto_gain_db, Some(-3.25));
        assert_eq!(parsed_at.gain_db, Some(1.5));
    }

    #[test]
    fn outer_base64_wrapper_roundtrip() {
        let cues = vec![HotCuePoint {
            index: 0,
            position_ms: 5_000,
            color: "#22c55e".to_string(),
            name: "Beat".to_string(),
        }];
        let geob = build_markers2_geob(None, &cues);
        let wrapped = wrap_serato_tag_base64(SERATO_MARKERS_V2_DESC, &geob);
        let unwrapped = unwrap_serato_tag_base64(&wrapped).expect("unwrap");
        assert_eq!(unwrapped, geob);
        assert_eq!(parse_markers2_geob(&unwrapped), cues);
    }

    #[test]
    fn mp3_id3_full_roundtrip_and_partial_update() {
        let tmp_dir = std::env::temp_dir();
        let path = tmp_dir.join(format!("waxlab_serato_full_test_{}.mp3", std::process::id()));
        let mut mp3_bytes = vec![0xff, 0xfb, 0x90, 0x00];
        mp3_bytes.resize(417, 0);
        std::fs::write(&path, &mp3_bytes).unwrap();

        let mut init_tag = Id3Tag::new();
        init_tag.set_title("Full Test");
        Encoder::new()
            .version(Version::Id3v24)
            .padding(512)
            .write_to_path(&init_tag, &path)
            .unwrap();

        let full = TrackCueData {
            main_cue_ms: Some(15_432),
            hot_cues: vec![HotCuePoint {
                index: 0,
                position_ms: 3_210,
                color: "#ef4444".to_string(),
                name: "Cue1".to_string(),
            }],
            has_embedded: true,
            has_cue_tags: true,
            saved_loops: Some(vec![SavedLoopPoint {
                index: 0,
                start_ms: 20_000,
                end_ms: 24_000,
                color: "#3b82f6".to_string(),
                locked: true,
                name: "Build".to_string(),
            }]),
            track_color: Some("#00d2bf".to_string()),
            bpm_lock: Some(true),
            beatgrid: Some(SeratoBeatGrid {
                non_terminal: vec![],
                terminal: BeatGridTerminalMarker {
                    position_sec: 0.425,
                    bpm: 124.0,
                },
            }),
            autotags: Some(SeratoAutotags {
                bpm: Some(124.0),
                auto_gain_db: Some(-2.1),
                gain_db: Some(0.0),
            }),
        };
        write_track_cues(&path, &full).unwrap();

        let partial = TrackCueData {
            main_cue_ms: Some(16_000),
            hot_cues: vec![HotCuePoint {
                index: 2,
                position_ms: 50_000,
                color: "#eab308".to_string(),
                name: "Drop".to_string(),
            }],
            ..Default::default()
        };
        write_track_cues(&path, &partial).unwrap();

        let read_back = read_track_cues(&path).unwrap();
        assert!(read_back.has_embedded);
        assert!(read_back.has_cue_tags);
        assert_eq!(read_back.main_cue_ms, Some(16_000));
        assert_eq!(read_back.hot_cues.len(), 1);
        assert_eq!(read_back.hot_cues[0].index, 2);
        assert_eq!(read_back.saved_loops.as_ref().map(|v| v.len()), Some(1));
        assert_eq!(read_back.track_color.as_deref(), Some("#00d2bf"));
        assert_eq!(read_back.bpm_lock, Some(true));
        assert_eq!(read_back.beatgrid.as_ref().map(|g| g.terminal.bpm), Some(124.0));
        assert_eq!(read_back.autotags.as_ref().and_then(|a| a.bpm), Some(124.0));

        let _ = std::fs::remove_file(&path);
    }
}
