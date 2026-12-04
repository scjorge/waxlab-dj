//! Change the volume of the audio data itself (as opposed to ReplayGain tags)
//!
//! - MP3: lossless, adjusts `global_gain` of every granule (like mp3gain), in 1.5 dB steps
//! - WAV / AIFF: scales the PCM samples in place
//! - FLAC: decode, scale, re-encode (lossless), metadata blocks are kept
//! - Opus: adjusts the header output gain, audio packets are untouched

use anyhow::Error;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Gain of one MP3 `global_gain` step: 20 * log10(2^(1/4))
pub const MP3_STEP_DB: f64 = 1.5051499783199058;

/// Whether the volume of this file can be changed
pub fn is_supported(path: &Path) -> bool {
    matches!(
        extension(path).as_str(),
        "mp3" | "wav" | "aif" | "aiff" | "flac" | "opus"
    )
}

/// Change volume of the file by `gain` dB, returns the gain actually applied
/// (MP3 can only change in 1.5 dB steps). With `no_clip_peak` (true peak in dBTP) MP3 steps are rounded down
/// so the result doesn't go over 0 dBTP.
pub fn apply_gain(path: &Path, gain: f64, no_clip_peak: Option<f64>) -> Result<f64, Error> {
    match extension(path).as_str() {
        "mp3" => {
            let mut steps = (gain / MP3_STEP_DB).round() as i32;
            if let Some(peak) = no_clip_peak {
                while steps > 0 && steps as f64 * MP3_STEP_DB > -peak {
                    steps -= 1;
                }
            }
            if steps == 0 {
                return Ok(0.0);
            }
            let mut data = std::fs::read(path)?;
            let steps = mp3::apply(&mut data, steps)?;
            write_atomic(path, &data)?;
            Ok(steps as f64 * MP3_STEP_DB)
        }
        "wav" => {
            let mut data = std::fs::read(path)?;
            pcm::apply_wav(&mut data, gain)?;
            write_atomic(path, &data)?;
            Ok(gain)
        }
        "aif" | "aiff" => {
            let mut data = std::fs::read(path)?;
            pcm::apply_aiff(&mut data, gain)?;
            write_atomic(path, &data)?;
            Ok(gain)
        }
        "flac" => {
            let data = flac::apply(path, gain)?;
            write_atomic(path, &data)?;
            Ok(gain)
        }
        "opus" => {
            let mut data = std::fs::read(path)?;
            let applied = opus::apply(&mut data, gain)?;
            write_atomic(path, &data)?;
            Ok(applied)
        }
        ext => Err(anyhow!("Changing volume of {ext} files is not supported")),
    }
}

fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

/// Write into temp file next to the original, then rename, so the original is never half written
fn write_atomic(path: &Path, data: &[u8]) -> Result<(), Error> {
    let mut tmp = PathBuf::from(path);
    tmp.set_file_name(format!(
        ".{}.onetagger-tmp",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    {
        let mut file = File::create(&tmp)?;
        file.write_all(data)?;
        file.sync_all()?;
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        std::fs::remove_file(&tmp).ok();
        return Err(e.into());
    }
    Ok(())
}

/// Linear factor of gain in dB
fn factor(gain: f64) -> f64 {
    10f64.powf(gain / 20.0)
}

pub(crate) mod mp3 {
    use anyhow::Error;

    const BITRATES_V1: [u32; 15] = [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320];
    const BITRATES_V2: [u32; 15] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160];

    /// MPEG Layer III frame header
    struct Header {
        mpeg1: bool,
        crc: bool,
        mono: bool,
        length: usize,
    }

    impl Header {
        fn parse(b: &[u8]) -> Option<Header> {
            if b.len() < 4 || b[0] != 0xFF || b[1] & 0xE0 != 0xE0 {
                return None;
            }
            let version = (b[1] >> 3) & 3;
            let layer = (b[1] >> 1) & 3;
            let bitrate = (b[2] >> 4) as usize;
            let rate = ((b[2] >> 2) & 3) as usize;
            // Layer III only, no reserved / free format values
            if version == 1 || layer != 1 || bitrate == 0 || bitrate == 15 || rate == 3 {
                return None;
            }
            let mpeg1 = version == 3;
            let sample_rate = match version {
                3 => [44100, 48000, 32000][rate],
                2 => [22050, 24000, 16000][rate],
                _ => [11025, 12000, 8000][rate],
            };
            let padding = ((b[2] >> 1) & 1) as usize;
            let length = match mpeg1 {
                true => 144000 * BITRATES_V1[bitrate] as usize / sample_rate + padding,
                false => 72000 * BITRATES_V2[bitrate] as usize / sample_rate + padding,
            };
            Some(Header {
                mpeg1,
                crc: b[1] & 1 == 0,
                mono: b[3] >> 6 == 3,
                length,
            })
        }

        fn side_info_len(&self) -> usize {
            match (self.mpeg1, self.mono) {
                (true, true) => 17,
                (true, false) => 32,
                (false, true) => 9,
                (false, false) => 17,
            }
        }

        /// Bit offsets of (part2_3_length, global_gain) of every granule / channel in side info
        fn granules(&self) -> Vec<(usize, usize)> {
            let channels = if self.mono { 1 } else { 2 };
            let (base, granules, size) = match self.mpeg1 {
                // main_data_begin(9) + private bits + scfsi(4 per channel), 59 bits per granule
                true => (if self.mono { 18 } else { 20 }, 2, 59),
                // main_data_begin(8) + private bits, 63 bits per granule
                false => (if self.mono { 9 } else { 10 }, 1, 63),
            };
            (0..granules * channels)
                .map(|i| (base + i * size, base + i * size + 21))
                .collect()
        }
    }

    fn get_bits(data: &[u8], offset: usize, count: usize) -> u32 {
        (0..count).fold(0, |v, i| {
            let bit = offset + i;
            (v << 1) | ((data[bit / 8] >> (7 - bit % 8)) & 1) as u32
        })
    }

    fn set_bits(data: &mut [u8], offset: usize, count: usize, value: u32) {
        for i in 0..count {
            let bit = offset + i;
            let mask = 1 << (7 - bit % 8);
            match (value >> (count - 1 - i)) & 1 {
                1 => data[bit / 8] |= mask,
                _ => data[bit / 8] &= !mask,
            }
        }
    }

    /// CRC-16 (poly 0x8005) used by MPEG audio
    pub(crate) fn crc16(bytes: impl Iterator<Item = u8>) -> u16 {
        let mut crc: u16 = 0xFFFF;
        for byte in bytes {
            for i in (0..8).rev() {
                let bit = ((byte >> i) & 1) as u16;
                let top = (crc >> 15) & 1;
                crc <<= 1;
                if top ^ bit == 1 {
                    crc ^= 0x8005;
                }
            }
        }
        crc
    }

    /// Start of audio data (skip ID3v2)
    fn audio_start(data: &[u8]) -> usize {
        if data.len() >= 10 && &data[0..3] == b"ID3" {
            let size = data[6..10].iter().fold(0usize, |s, b| (s << 7) | (*b as usize & 0x7F));
            let footer = if data[5] & 0x10 != 0 { 10 } else { 0 };
            return 10 + size + footer;
        }
        0
    }

    /// Valid frame header at `pos` followed by another valid header (avoids false syncs)
    fn frame_at(data: &[u8], pos: usize) -> Option<Header> {
        let header = Header::parse(&data[pos..])?;
        let next = pos + header.length;
        if next + 4 <= data.len() && Header::parse(&data[next..]).is_none() {
            // Last frame can be followed by tags
            if !(data[next..].starts_with(b"TAG")
                || data[next..].starts_with(b"APETAGEX")
                || data[next..].starts_with(b"LYRICS"))
            {
                return None;
            }
        }
        Some(header)
    }

    /// Visit all audio frames, calls `f(frame_offset, header)`
    fn frames(data: &[u8], mut f: impl FnMut(usize, &Header)) -> Result<usize, Error> {
        let mut pos = audio_start(data);
        let mut count = 0;
        while pos + 4 <= data.len() {
            if let Some(header) = frame_at(data, pos) {
                if pos + header.length > data.len() {
                    break;
                }
                f(pos, &header);
                count += 1;
                pos += header.length;
                continue;
            }
            // Trailing tags
            if count > 0
                && (data[pos..].starts_with(b"TAG")
                    || data[pos..].starts_with(b"APETAGEX")
                    || data[pos..].starts_with(b"LYRICS"))
            {
                break;
            }
            // Junk, resync
            pos += 1;
        }
        if count == 0 {
            return Err(anyhow!("No MPEG Layer III frames found"));
        }
        Ok(count)
    }

    /// Add `steps` to global gain of every granule. Steps are limited so (almost) no audible granule over/underflows,
    /// returns the steps actually applied.
    pub fn apply(data: &mut [u8], steps: i32) -> Result<i32, Error> {
        // Global gain histogram of audible granules
        let mut histogram = [0usize; 256];
        frames(data, |pos, header| {
            let side = pos + 4 + if header.crc { 2 } else { 0 };
            for (len, gain) in header.granules() {
                if get_bits(&data[side..], len, 12) > 0 {
                    histogram[get_bits(&data[side..], gain, 8) as usize] += 1;
                }
            }
        })?;
        // A few near silent granules (eg. global gain 0 in the last frame) may saturate, at most 0.1%
        let total: usize = histogram.iter().sum();
        let saturating = |steps: i32| -> usize {
            histogram
                .iter()
                .enumerate()
                .filter(|(g, _)| *g as i32 + steps < 0 || *g as i32 + steps > 255)
                .map(|(_, c)| c)
                .sum()
        };
        let mut steps = steps;
        while steps != 0 && saturating(steps) * 1000 > total {
            steps -= steps.signum();
        }
        if steps == 0 {
            return Ok(0);
        }

        // Positions first, the closure can't borrow data mutably
        let mut positions = vec![];
        frames(data, |pos, header| {
            positions.push((pos, header.crc, header.side_info_len(), header.granules()))
        })?;
        for (pos, crc, side_len, granules) in positions {
            let side = pos + 4 + if crc { 2 } else { 0 };
            // Skip frames without audio (Xing / LAME Info frame has its own CRC over side info)
            if granules.iter().all(|(len, _)| get_bits(&data[side..], *len, 12) == 0) {
                continue;
            }
            for (_, gain) in granules {
                let g = get_bits(&data[side..], gain, 8) as i32;
                set_bits(&mut data[side..], gain, 8, (g + steps).clamp(0, 255) as u32);
            }
            if crc {
                let crc = crc16(
                    data[pos + 2..pos + 4]
                        .iter()
                        .chain(data[side..side + side_len].iter())
                        .copied(),
                );
                data[pos + 4..pos + 6].copy_from_slice(&crc.to_be_bytes());
            }
        }
        Ok(steps)
    }

    #[cfg(test)]
    pub(crate) fn global_gains(data: &[u8]) -> Vec<u32> {
        let mut out = vec![];
        frames(data, |pos, header| {
            let side = pos + 4 + if header.crc { 2 } else { 0 };
            for (len, gain) in header.granules() {
                if get_bits(&data[side..], len, 12) > 0 {
                    out.push(get_bits(&data[side..], gain, 8));
                }
            }
        })
        .unwrap();
        out
    }
}

pub(crate) mod pcm {
    use anyhow::Error;

    /// PCM sample layout
    pub struct Format {
        pub bits: u16,
        pub float: bool,
        pub little_endian: bool,
        /// 8 bit WAV is unsigned
        pub unsigned8: bool,
    }

    /// Scale samples in place, saturating
    pub fn scale(data: &mut [u8], format: &Format, gain: f64) -> Result<(), Error> {
        let f = super::factor(gain);
        let bytes = (format.bits as usize + 7) / 8;
        if format.float {
            match bytes {
                4 => {
                    for c in data.chunks_exact_mut(4) {
                        let v = if format.little_endian {
                            f32::from_le_bytes(c.try_into()?)
                        } else {
                            f32::from_be_bytes(c.try_into()?)
                        };
                        let v = (v as f64 * f) as f32;
                        c.copy_from_slice(&if format.little_endian {
                            v.to_le_bytes()
                        } else {
                            v.to_be_bytes()
                        });
                    }
                }
                8 => {
                    for c in data.chunks_exact_mut(8) {
                        let v = if format.little_endian {
                            f64::from_le_bytes(c.try_into()?)
                        } else {
                            f64::from_be_bytes(c.try_into()?)
                        };
                        let v = v * f;
                        c.copy_from_slice(&if format.little_endian {
                            v.to_le_bytes()
                        } else {
                            v.to_be_bytes()
                        });
                    }
                }
                _ => return Err(anyhow!("Unsupported float sample size: {} bits", format.bits)),
            }
            return Ok(());
        }
        if !(1..=4).contains(&bytes) {
            return Err(anyhow!("Unsupported sample size: {} bits", format.bits));
        }
        let max = (1i64 << (bytes * 8 - 1)) - 1;
        let min = -(1i64 << (bytes * 8 - 1));
        for c in data.chunks_exact_mut(bytes) {
            // Read as sign extended integer
            let mut v: i64 = 0;
            for i in 0..bytes {
                let b = if format.little_endian { c[bytes - 1 - i] } else { c[i] };
                v = (v << 8) | b as i64;
            }
            if bytes == 1 && format.unsigned8 {
                v -= 128;
            } else {
                let shift = 64 - bytes * 8;
                v = (v << shift) >> shift;
            }
            let mut v = ((v as f64) * f).round().clamp(min as f64, max as f64) as i64;
            if bytes == 1 && format.unsigned8 {
                v += 128;
            }
            for i in 0..bytes {
                let b = ((v >> (8 * i)) & 0xFF) as u8;
                if format.little_endian {
                    c[i] = b
                } else {
                    c[bytes - 1 - i] = b
                }
            }
        }
        Ok(())
    }

    /// RIFF / IFF chunks: (id, data start, data length)
    fn chunks(data: &[u8], start: usize, big_endian: bool) -> Vec<([u8; 4], usize, usize)> {
        let mut out = vec![];
        let mut pos = start;
        while pos + 8 <= data.len() {
            let id: [u8; 4] = data[pos..pos + 4].try_into().unwrap();
            let size: [u8; 4] = data[pos + 4..pos + 8].try_into().unwrap();
            let size = if big_endian {
                u32::from_be_bytes(size)
            } else {
                u32::from_le_bytes(size)
            } as usize;
            let len = size.min(data.len() - pos - 8);
            out.push((id, pos + 8, len));
            pos += 8 + size + (size & 1);
        }
        out
    }

    pub fn apply_wav(data: &mut [u8], gain: f64) -> Result<(), Error> {
        if data.len() < 12 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" {
            return Err(anyhow!("Not a WAV file"));
        }
        let chunks = chunks(data, 12, false);
        let (_, fmt, fmt_len) = chunks
            .iter()
            .find(|c| &c.0 == b"fmt ")
            .copied()
            .ok_or(anyhow!("Missing fmt chunk"))?;
        if fmt_len < 16 {
            return Err(anyhow!("Invalid fmt chunk"));
        }
        let mut tag = u16::from_le_bytes([data[fmt], data[fmt + 1]]);
        // WAVE_FORMAT_EXTENSIBLE, real format in sub format GUID
        if tag == 0xFFFE && fmt_len >= 26 {
            tag = u16::from_le_bytes([data[fmt + 24], data[fmt + 25]]);
        }
        let bits = u16::from_le_bytes([data[fmt + 14], data[fmt + 15]]);
        let float = match tag {
            1 => false,
            3 => true,
            t => return Err(anyhow!("Unsupported WAV format: {t}")),
        };
        let (_, start, len) = chunks
            .iter()
            .find(|c| &c.0 == b"data")
            .copied()
            .ok_or(anyhow!("Missing data chunk"))?;
        scale(
            &mut data[start..start + len],
            &Format {
                bits,
                float,
                little_endian: true,
                unsigned8: true,
            },
            gain,
        )
    }

    pub fn apply_aiff(data: &mut [u8], gain: f64) -> Result<(), Error> {
        if data.len() < 12 || &data[0..4] != b"FORM" || !(&data[8..12] == b"AIFF" || &data[8..12] == b"AIFC") {
            return Err(anyhow!("Not an AIFF file"));
        }
        let aifc = &data[8..12] == b"AIFC";
        let chunks = chunks(data, 12, true);
        let (_, comm, comm_len) = chunks
            .iter()
            .find(|c| &c.0 == b"COMM")
            .copied()
            .ok_or(anyhow!("Missing COMM chunk"))?;
        if comm_len < 18 {
            return Err(anyhow!("Invalid COMM chunk"));
        }
        let bits = u16::from_be_bytes([data[comm + 6], data[comm + 7]]);
        let (float, little_endian) = match aifc && comm_len >= 22 {
            true => match &data[comm + 18..comm + 22] {
                b"NONE" | b"twos" => (false, false),
                b"sowt" => (false, true),
                b"fl32" | b"FL32" | b"fl64" | b"FL64" => (true, false),
                c => return Err(anyhow!("Unsupported AIFC compression: {}", String::from_utf8_lossy(c))),
            },
            false => (false, false),
        };
        let (_, ssnd, ssnd_len) = chunks
            .iter()
            .find(|c| &c.0 == b"SSND")
            .copied()
            .ok_or(anyhow!("Missing SSND chunk"))?;
        let offset = u32::from_be_bytes(data[ssnd..ssnd + 4].try_into()?) as usize;
        let start = ssnd + 8 + offset;
        let end = ssnd + ssnd_len;
        if start > end {
            return Err(anyhow!("Invalid SSND chunk"));
        }
        scale(
            &mut data[start..end],
            &Format {
                bits,
                float,
                little_endian,
                unsigned8: false,
            },
            gain,
        )
    }
}

pub(crate) mod flac {
    use anyhow::Error;
    use claxon::FlacReader;
    use flacenc::component::BitRepr;
    use flacenc::error::Verify;
    use std::path::Path;

    /// Metadata blocks: (type, data including 4 byte header)
    fn metadata_blocks(data: &[u8]) -> Result<(Vec<(u8, &[u8])>, usize), Error> {
        if !data.starts_with(b"fLaC") {
            return Err(anyhow!("Not a FLAC file"));
        }
        let mut blocks = vec![];
        let mut pos = 4;
        loop {
            if pos + 4 > data.len() {
                return Err(anyhow!("Truncated FLAC metadata"));
            }
            let last = data[pos] & 0x80 != 0;
            let kind = data[pos] & 0x7F;
            let len = u32::from_be_bytes([0, data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
            if pos + 4 + len > data.len() {
                return Err(anyhow!("Truncated FLAC metadata"));
            }
            blocks.push((kind, &data[pos..pos + 4 + len]));
            pos += 4 + len;
            if last {
                break;
            }
        }
        Ok((blocks, pos))
    }

    /// Decode, scale and re-encode, returns new file content
    pub fn apply(path: &Path, gain: f64) -> Result<Vec<u8>, Error> {
        let original = std::fs::read(path)?;
        let mut reader = FlacReader::new(std::io::Cursor::new(&original))?;
        let info = reader.streaminfo();
        let bits = info.bits_per_sample;
        let max = (1i64 << (bits - 1)) - 1;
        let min = -(1i64 << (bits - 1));
        let f = super::factor(gain);
        let mut samples = Vec::with_capacity(info.samples.unwrap_or(0) as usize * info.channels as usize);
        for s in reader.samples() {
            samples.push(((s? as f64) * f).round().clamp(min as f64, max as f64) as i32);
        }

        let config = flacenc::config::Encoder::default()
            .into_verified()
            .map_err(|e| anyhow!("FLAC encoder config: {:?}", e.1))?;
        let source = flacenc::source::MemSource::from_samples(
            &samples,
            info.channels as usize,
            bits as usize,
            info.sample_rate as usize,
        );
        let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
            .map_err(|e| anyhow!("FLAC encoding failed: {e:?}"))?;
        let mut sink = flacenc::bitsink::ByteSink::new();
        stream
            .write(&mut sink)
            .map_err(|e| anyhow!("FLAC encoding failed: {e:?}"))?;
        let encoded = sink.as_slice();

        // New STREAMINFO + frames, original metadata (tags, pictures...) except STREAMINFO and SEEKTABLE (offsets changed)
        let (new_blocks, frames_start) = metadata_blocks(encoded)?;
        let streaminfo = new_blocks
            .iter()
            .find(|b| b.0 == 0)
            .ok_or(anyhow!("Encoder didn't write STREAMINFO"))?
            .1;
        let (old_blocks, _) = metadata_blocks(&original)?;
        let keep: Vec<&[u8]> = old_blocks
            .iter()
            .filter(|b| b.0 != 0 && b.0 != 3)
            .map(|b| b.1)
            .collect();

        let mut out = Vec::with_capacity(original.len());
        out.extend_from_slice(b"fLaC");
        let all: Vec<&[u8]> = std::iter::once(streaminfo).chain(keep.into_iter()).collect();
        for (i, block) in all.iter().enumerate() {
            let mut header = block[0] & 0x7F;
            if i == all.len() - 1 {
                header |= 0x80;
            }
            out.push(header);
            out.extend_from_slice(&block[1..]);
        }
        out.extend_from_slice(&encoded[frames_start..]);
        Ok(out)
    }
}

pub(crate) mod opus {
    use anyhow::Error;

    /// Ogg page CRC (poly 0x04C11DB7, no reflection)
    fn crc32(data: &[u8]) -> u32 {
        let mut crc: u32 = 0;
        for byte in data {
            crc ^= (*byte as u32) << 24;
            for _ in 0..8 {
                crc = if crc & 0x8000_0000 != 0 {
                    (crc << 1) ^ 0x04C1_1DB7
                } else {
                    crc << 1
                };
            }
        }
        crc
    }

    /// Add gain to OpusHead output gain (Q7.8 dB), returns applied gain
    pub fn apply(data: &mut [u8], gain: f64) -> Result<f64, Error> {
        if data.len() < 27 || &data[0..4] != b"OggS" {
            return Err(anyhow!("Not an Ogg file"));
        }
        let segments = data[26] as usize;
        let header_len = 27 + segments;
        let page_len = header_len + data[27..header_len].iter().map(|s| *s as usize).sum::<usize>();
        if page_len > data.len() || !data[header_len..].starts_with(b"OpusHead") || page_len < header_len + 18 {
            return Err(anyhow!("Missing OpusHead"));
        }
        let at = header_len + 16;
        let old = i16::from_le_bytes([data[at], data[at + 1]]) as i32;
        let new = (old + (gain * 256.0).round() as i32).clamp(i16::MIN as i32, i16::MAX as i32);
        data[at..at + 2].copy_from_slice(&(new as i16).to_le_bytes());
        // CRC with the CRC field zeroed
        data[22..26].fill(0);
        let crc = crc32(&data[..page_len]);
        data[22..26].copy_from_slice(&crc.to_le_bytes());
        Ok((new - old) as f64 / 256.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Loudness;
    use flacenc::component::BitRepr;
    use flacenc::error::Verify;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("onetagger-apply-tests");
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    /// 1 kHz stereo sine samples at dBFS
    fn sine(dbfs: f64, seconds: u32, bits: u32) -> Vec<i32> {
        let amp = 10f64.powf(dbfs / 20.0) * ((1i64 << (bits - 1)) - 1) as f64;
        (0..48000 * seconds)
            .flat_map(|n| {
                let s = (amp * (2.0 * std::f64::consts::PI * 1000.0 * n as f64 / 48000.0).sin()).round() as i32;
                [s, s]
            })
            .collect()
    }

    #[test]
    fn wav_gain() {
        let path = temp("gain.wav");
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48000,
            bits_per_sample: 24,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(&path, spec).unwrap();
        for s in sine(-20.0, 5, 24) {
            writer.write_sample(s).unwrap();
        }
        writer.finalize().unwrap();

        assert_eq!(apply_gain(&path, -6.0, None).unwrap(), -6.0);
        let m = Loudness::analyze_file(&path).unwrap();
        assert!((m.loudness + 26.0).abs() < 0.1, "loudness {}", m.loudness);
    }

    #[test]
    fn flac_gain_keeps_tags() {
        let path = temp("gain.flac");
        let samples = sine(-20.0, 5, 16);
        let config = flacenc::config::Encoder::default().into_verified().unwrap();
        let source = flacenc::source::MemSource::from_samples(&samples, 2, 16, 48000);
        let stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size).unwrap();
        let mut sink = flacenc::bitsink::ByteSink::new();
        stream.write(&mut sink).unwrap();
        std::fs::write(&path, sink.as_slice()).unwrap();
        Loudness::write_tags(&path, Some((1.0, 0.1, -19.0)), None, false).unwrap();

        assert_eq!(apply_gain(&path, 6.0, None).unwrap(), 6.0);
        // Still a valid FLAC with the same length, louder by 6 dB, tags kept
        let mut reader = claxon::FlacReader::open(&path).unwrap();
        assert_eq!(reader.streaminfo().samples, Some(48000 * 5));
        let decoded: Vec<i32> = reader.samples().map(|s| s.unwrap()).collect();
        assert_eq!(decoded.len(), samples.len());
        let ratio = decoded.iter().map(|s| s.abs()).max().unwrap() as f64
            / samples.iter().map(|s| s.abs()).max().unwrap() as f64;
        assert!((20.0 * ratio.log10() - 6.0).abs() < 0.01, "ratio {ratio}");
        let tag = waxlab_tag::Tag::load_file(&path, false).unwrap();
        assert_eq!(tag.tag().get_raw("REPLAYGAIN_TRACK_GAIN").unwrap(), vec!["+1.00 dB"]);
    }

    #[test]
    fn mp3_crc() {
        // CRC-16 (poly 0x8005, init 0xFFFF, not reflected) check value
        assert_eq!(mp3::crc16(b"123456789".iter().copied()), 0xAEE7);
    }

    #[test]
    fn opus_header_gain() {
        // OggS page with single OpusHead packet
        let mut head = b"OpusHead".to_vec();
        head.extend_from_slice(&[1, 2, 0x38, 0x01, 0x80, 0xBB, 0, 0, 0x00, 0x01, 0]);
        let mut page = b"OggS".to_vec();
        page.extend_from_slice(&[
            0,
            2,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            1,
            head.len() as u8,
        ]);
        page.extend_from_slice(&head);
        // Existing gain +1 dB (0x0100), add -3.5 dB
        assert_eq!(opus::apply(&mut page, -3.5).unwrap(), -3.5);
        let at = 28 + 16;
        assert_eq!(i16::from_le_bytes([page[at], page[at + 1]]), 256 - 896);
        assert_ne!(&page[22..26], &[0, 0, 0, 0]);
    }
}
