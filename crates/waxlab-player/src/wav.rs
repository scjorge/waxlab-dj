use crate::AudioSource;
use anyhow::Error;
use rodio::{Decoder, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

pub struct WAVSource {
    path: PathBuf,
    duration: u128,
}

impl WAVSource {
    pub fn new(path: impl AsRef<Path>) -> Result<WAVSource, Error> {
        let mut wav = WAVSource {
            path: path.as_ref().to_owned(),
            duration: 0,
        };
        // Get duration from decoder
        wav.duration = wav
            .get_source()?
            .total_duration()
            .ok_or(anyhow!("Missing duration"))?
            .as_millis();

        Ok(wav)
    }
}

impl AudioSource for WAVSource {
    // Get duration
    fn duration(&self) -> u128 {
        self.duration
    }

    // Get rodio decoder
    fn get_source(&self) -> Result<Box<dyn Source<Item = i16> + Send>, Error> {
        Ok(Box::new(Decoder::new_wav(BufReader::new(File::open(&self.path)?))?))
    }
}
