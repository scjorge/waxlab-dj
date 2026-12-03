use std::time::Duration;
use anyhow::Error;
use lofty::file::AudioFile;
use std::path::{PathBuf, Path};
use std::io::BufReader;
use std::fs::File;
use rodio::{Source, Decoder};

use crate::AudioSource;

pub struct OGGSource {
    path: PathBuf,
    duration: Duration,
}

impl OGGSource {
    pub fn new(path: impl AsRef<Path>) -> Result<OGGSource, Error> {
        // Get duration (skip tag parsing so malformed tags don't block playback)
        let opts = lofty::config::ParseOptions::new()
            .read_tags(false)
            .parsing_mode(lofty::config::ParsingMode::Relaxed);
        let file = lofty::probe::Probe::open(&path)?
            .options(opts)
            .read()?;
        let duration = file.properties().duration();

        Ok(OGGSource {
            duration,
            path: path.as_ref().into()
        })
    }
}

impl AudioSource for OGGSource {
    fn duration(&self) -> u128 {
        self.duration.as_millis()
    }

    fn get_source(&self) -> Result<Box<dyn Source<Item = i16> + Send>, Error> {
        // Use rodio vorbis
        Ok(Box::new(Decoder::new_vorbis(BufReader::new(File::open(&self.path)?))?))
    }
}

