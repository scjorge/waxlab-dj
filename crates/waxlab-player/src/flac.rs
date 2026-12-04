use crate::AudioSource;
use anyhow::Error;
use rodio::{Decoder, Source};
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

pub struct FLACSource {
    path: PathBuf,
    duration: u128,
}

impl FLACSource {
    pub fn new(path: impl AsRef<Path>) -> Result<FLACSource, Error> {
        let mut flac = FLACSource {
            path: path.as_ref().to_owned(),
            duration: 0,
        };
        // Get duration from decoder
        flac.duration = flac
            .get_source()?
            .total_duration()
            .ok_or(anyhow!("Missing duration"))?
            .as_millis();

        Ok(flac)
    }
}

impl AudioSource for FLACSource {
    // Get duration
    fn duration(&self) -> u128 {
        self.duration
    }

    // Get rodio decoder
    fn get_source(&self) -> Result<Box<dyn Source<Item = i16> + Send>, Error> {
        Ok(Box::new(Decoder::new_flac(BufReader::new(File::open(&self.path)?))?))
    }
}
