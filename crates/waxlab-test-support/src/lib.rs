//! Test-only helpers shared by every crate (use as a `dev-dependency`).
//!
//! - [`TestDir`]: temporary directory removed on drop; never inside the user's data.
//! - [`Fixture`]: audio files generated with ffmpeg on the fly (no binary fixtures in git).
//!
//! Tests needing ffmpeg go through [`ffmpeg`], which prints a visible `SKIP` when it's missing and
//! fails when `WL_REQUIRE_FFMPEG=1` (CI).

use std::path::{Path, PathBuf};

pub use tempfile;

/// ffmpeg for tests, see `waxlab_media::ffmpeg_for_test`
pub fn ffmpeg(test: &str) -> Option<&'static str> {
    waxlab_media::ffmpeg_for_test(test)
}

/// Temporary directory for one test
pub struct TestDir(tempfile::TempDir);

impl TestDir {
    pub fn new(prefix: &str) -> TestDir {
        TestDir(
            tempfile::Builder::new()
                .prefix(&format!("wl_{prefix}_"))
                .tempdir()
                .expect("temp dir"),
        )
    }
    pub fn path(&self) -> &Path {
        self.0.path()
    }
    pub fn join(&self, p: impl AsRef<Path>) -> PathBuf {
        self.0.path().join(p)
    }
    /// Names of the entries directly inside the directory, sorted
    pub fn names(&self) -> Vec<String> {
        list_names(self.path())
    }
}

/// The real disk, except that the trash is a folder of the test: a real trash call would move
/// files into the user's own trash. Wrap it in `FaultFs` to inject failures.
pub struct LocalTrash {
    pub dir: PathBuf,
    /// Act as a drive without a trash (a USB stick on Windows): trashing fails, nothing moves
    pub unavailable: bool,
}

impl LocalTrash {
    pub fn new(dir: impl Into<PathBuf>) -> LocalTrash {
        let dir = dir.into();
        let _ = waxlab_fs::create_dir_all(waxlab_fs::real(), &dir);
        LocalTrash {
            dir,
            unavailable: false,
        }
    }

    /// A drive without a trash: every trash call fails with `TrashUnavailable`
    pub fn without_trash(dir: impl Into<PathBuf>) -> LocalTrash {
        LocalTrash {
            unavailable: true,
            ..LocalTrash::new(dir)
        }
    }

    /// The names of what was trashed, sorted
    pub fn trashed(&self) -> Vec<String> {
        list_names(&self.dir)
    }
}

impl waxlab_fs::FileSystem for LocalTrash {
    fn symlink_metadata(&self, p: &Path) -> waxlab_fs::FsResult<std::fs::Metadata> {
        waxlab_fs::real().symlink_metadata(p)
    }
    fn metadata(&self, p: &Path) -> waxlab_fs::FsResult<std::fs::Metadata> {
        waxlab_fs::real().metadata(p)
    }
    fn read_dir(&self, p: &Path) -> waxlab_fs::FsResult<Vec<PathBuf>> {
        waxlab_fs::real().read_dir(p)
    }
    fn read_link(&self, p: &Path) -> waxlab_fs::FsResult<PathBuf> {
        waxlab_fs::real().read_link(p)
    }
    fn canonicalize(&self, p: &Path) -> waxlab_fs::FsResult<PathBuf> {
        waxlab_fs::real().canonicalize(p)
    }
    fn same_file(&self, a: &Path, b: &Path) -> bool {
        waxlab_fs::real().same_file(a, b)
    }
    fn create_dir(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().create_dir(p)
    }
    fn copy_file_new(&self, from: &Path, to: &Path) -> waxlab_fs::FsResult<u64> {
        waxlab_fs::real().copy_file_new(from, to)
    }
    fn write_new(&self, p: &Path, data: &[u8]) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().write_new(p, data)
    }
    fn sync_file(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().sync_file(p)
    }
    fn sync_dir(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().sync_dir(p)
    }
    fn rename(&self, from: &Path, to: &Path) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().rename(from, to)
    }
    fn remove_file(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().remove_file(p)
    }
    fn remove_dir(&self, p: &Path) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().remove_dir(p)
    }
    fn symlink(&self, target: &Path, link: &Path, target_is_dir: bool) -> waxlab_fs::FsResult<()> {
        waxlab_fs::real().symlink(target, link, target_is_dir)
    }
    fn trash(&self, paths: &[PathBuf]) -> waxlab_fs::FsResult<()> {
        if let (true, Some(first)) = (self.unavailable, paths.first()) {
            return Err(waxlab_fs::FsError::TrashUnavailable {
                path: first.clone(),
                reason: "removable drive".into(),
            });
        }
        for p in paths {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let to = waxlab_fs::unique_dest_path(self, &self.dir, &name, false);
            waxlab_fs::real().rename(p, &to)?;
        }
        Ok(())
    }
}

/// Sorted entry names of `dir`
pub fn list_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Audio container/codec of a generated fixture
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Wav,
    Aiff,
    Flac,
    Mp3,
    M4a,
    Ogg,
    Opus,
}

impl Format {
    pub const ALL: [Format; 7] = [
        Format::Wav,
        Format::Aiff,
        Format::Flac,
        Format::Mp3,
        Format::M4a,
        Format::Ogg,
        Format::Opus,
    ];

    pub fn ext(self) -> &'static str {
        match self {
            Format::Wav => "wav",
            Format::Aiff => "aiff",
            Format::Flac => "flac",
            Format::Mp3 => "mp3",
            Format::M4a => "m4a",
            Format::Ogg => "ogg",
            Format::Opus => "opus",
        }
    }

    fn codec_args(self) -> &'static [&'static str] {
        match self {
            Format::Wav => &["-c:a", "pcm_s16le"],
            Format::Aiff => &["-c:a", "pcm_s16be"],
            Format::Flac => &["-c:a", "flac"],
            Format::Mp3 => &["-c:a", "libmp3lame", "-b:a", "192k", "-id3v2_version", "3"],
            Format::M4a => &["-c:a", "aac", "-b:a", "128k"],
            Format::Ogg => &["-c:a", "libvorbis", "-q:a", "4"],
            Format::Opus => &["-c:a", "libopus", "-b:a", "96k"],
        }
    }
}

/// Builder for a generated audio file
#[derive(Debug, Clone)]
pub struct Fixture {
    format: Format,
    seconds: f32,
    frequency: u32,
    channels: u8,
    tags: Vec<(String, String)>,
    name: Option<String>,
}

impl Fixture {
    pub fn new(format: Format) -> Fixture {
        Fixture {
            format,
            seconds: 1.0,
            frequency: 440,
            channels: 2,
            tags: vec![],
            name: None,
        }
    }
    pub fn seconds(mut self, s: f32) -> Self {
        self.seconds = s;
        self
    }
    pub fn frequency(mut self, hz: u32) -> Self {
        self.frequency = hz;
        self
    }
    pub fn mono(mut self) -> Self {
        self.channels = 1;
        self
    }
    /// ffmpeg metadata key (`title`, `artist`, `album`, `genre`, `date`, `track`…)
    pub fn tag(mut self, key: &str, value: &str) -> Self {
        self.tags.push((key.to_string(), value.to_string()));
        self
    }
    /// File name including extension (default `sine.<ext>`); may use any case/unicode
    pub fn name(mut self, name: &str) -> Self {
        self.name = Some(name.to_string());
        self
    }

    /// Generate into `dir`. None (with SKIP) when ffmpeg is missing locally.
    pub fn write(&self, dir: &Path) -> Option<PathBuf> {
        let ff = ffmpeg("fixture")?;
        let name = self
            .name
            .clone()
            .unwrap_or_else(|| format!("sine.{}", self.format.ext()));
        let out = dir.join(name);
        // ffmpeg picks the muxer from the extension: give it the real one when the name differs
        let muxer = match self.format {
            Format::Wav => "wav",
            Format::Aiff => "aiff",
            Format::Flac => "flac",
            Format::Mp3 => "mp3",
            Format::M4a => "ipod",
            Format::Ogg | Format::Opus => "ogg",
        };
        let run = |codec: &[&str]| {
            let mut job = waxlab_media::FfmpegJob::new()
                .input_with(
                    ["-f", "lavfi"],
                    format!(
                        "sine=frequency={}:duration={}:sample_rate=48000",
                        self.frequency, self.seconds
                    ),
                )
                .args(["-ac", &self.channels.to_string()])
                .args(codec);
            for (k, v) in &self.tags {
                job = job.arg("-metadata").arg(format!("{k}={v}"));
            }
            let mut args = job.args(["-f", muxer]).as_args().to_vec();
            args.push(out.clone().into_os_string());
            waxlab_media::run_ffmpeg(ff.as_ref(), &args, &waxlab_media::Control::default()).is_ok()
        };
        // Some ffmpeg builds (eg. Homebrew) lack libvorbis: use the built-in encoder
        let ok = run(self.format.codec_args())
            || (self.format == Format::Ogg && run(&["-c:a", "vorbis", "-strict", "-2", "-ac", "2"]));
        assert!(ok, "ffmpeg failed generating {out:?}");
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_every_format_with_tags_and_unusual_names() {
        let dir = TestDir::new("fixtures");
        for f in Format::ALL {
            let Some(p) = Fixture::new(f).tag("title", "Título ✓").write(dir.path()) else {
                return;
            };
            assert!(std::fs::metadata(&p).unwrap().len() > 100, "{p:?}");
        }
        let odd = Fixture::new(Format::Mp3)
            .name("Ação – Faixa 01 🎧.MP3")
            .write(dir.path())
            .unwrap();
        assert!(odd.exists());
        assert_eq!(dir.names().len(), Format::ALL.len() + 1);
    }
}
