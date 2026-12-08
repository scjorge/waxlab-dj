//! User-facing errors (phase 5.2): the errors the app knows (disk, ffmpeg) get a stable code the
//! interface translates (`errors.<code>` in `client/src/i18n/<language>/errors.ts`), with the data the
//! message needs (path, preset...). Anything else keeps its text.

use std::collections::BTreeMap;
use std::error::Error as StdError;
use waxlab_fs::FsError;
use waxlab_media::MediaError;

/// A translatable error: `code` (e.g. `fs.noSpace`) and its parameters
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCode {
    pub code: &'static str,
    pub params: BTreeMap<String, String>,
}

impl ErrorCode {
    fn new(code: &'static str) -> Self {
        ErrorCode {
            code,
            params: BTreeMap::new(),
        }
    }

    fn with(mut self, key: &str, value: impl ToString) -> Self {
        self.params.insert(key.to_string(), value.to_string());
        self
    }
}

/// Every code `describe` can give (the client must translate each one: tested in waxlab-ui)
pub const CODES: &[&str] = &[
    "fs.notFound",
    "fs.alreadyExists",
    "fs.permissionDenied",
    "fs.inUse",
    "fs.noSpace",
    "fs.crossDevice",
    "fs.conflict",
    "fs.invalid",
    "fs.cancelled",
    "fs.trashUnavailable",
    "fs.mismatch",
    "fs.io",
    "media.ffmpegMissing",
    "media.unknownPreset",
    "media.encoderMissing",
    "media.ffmpeg",
    "media.cancelled",
    "jobs.busy",
];

fn fs_code(e: &FsError) -> ErrorCode {
    let path = |code, p: &std::path::Path| ErrorCode::new(code).with("path", p.display());
    match e {
        FsError::NotFound(p) => path("fs.notFound", p),
        FsError::AlreadyExists(p) => path("fs.alreadyExists", p),
        FsError::PermissionDenied(p) => path("fs.permissionDenied", p),
        FsError::InUse(p) => path("fs.inUse", p),
        FsError::NoSpace(p) => path("fs.noSpace", p),
        FsError::CrossDevice(p) => path("fs.crossDevice", p),
        FsError::Conflict { path: p, reason } => path("fs.conflict", p).with("reason", reason),
        FsError::Invalid(name) => ErrorCode::new("fs.invalid").with("name", name),
        FsError::Cancelled => ErrorCode::new("fs.cancelled"),
        FsError::TrashUnavailable { path: p, reason } => path("fs.trashUnavailable", p).with("reason", reason),
        FsError::Mismatch(p) => path("fs.mismatch", p),
        FsError::Io { path: p, source } => path("fs.io", p).with("detail", source),
    }
}

fn media_code(e: &MediaError) -> ErrorCode {
    match e {
        MediaError::FfmpegMissing => ErrorCode::new("media.ffmpegMissing"),
        MediaError::UnknownPreset(p) => ErrorCode::new("media.unknownPreset").with("preset", p),
        MediaError::EncoderMissing { preset, tried } => ErrorCode::new("media.encoderMissing")
            .with("preset", preset)
            .with("tried", tried),
        MediaError::Ffmpeg { detail } => ErrorCode::new("media.ffmpeg").with("detail", detail),
        MediaError::Cancelled => ErrorCode::new("media.cancelled"),
        MediaError::Fs(e) => fs_code(e),
        MediaError::Io(e) => io_code(e).unwrap_or_else(|| ErrorCode::new("media.ffmpeg").with("detail", e)),
    }
}

/// A bare `io::Error` has no path (the interface leaves it out of the message): only the kinds
/// worth a message of their own
fn io_code(e: &std::io::Error) -> Option<ErrorCode> {
    use std::io::ErrorKind;
    let code = match e.kind() {
        ErrorKind::NotFound => "fs.notFound",
        ErrorKind::PermissionDenied => "fs.permissionDenied",
        ErrorKind::StorageFull => "fs.noSpace",
        _ => return None,
    };
    Some(ErrorCode::new(code))
}

/// The code of the first error of the chain the app knows
pub fn describe(err: &(dyn StdError + 'static)) -> Option<ErrorCode> {
    let mut cur: Option<&(dyn StdError + 'static)> = Some(err);
    while let Some(e) = cur {
        if let Some(e) = e.downcast_ref::<FsError>() {
            return Some(fs_code(e));
        }
        if let Some(e) = e.downcast_ref::<MediaError>() {
            return Some(media_code(e));
        }
        if let Some(crate::jobs::JobError::Busy(_)) = e.downcast_ref::<crate::jobs::JobError>() {
            return Some(ErrorCode::new("jobs.busy"));
        }
        if let Some(e) = e.downcast_ref::<std::io::Error>() {
            if let Some(c) = io_code(e) {
                return Some(c);
            }
        }
        cur = e.source();
    }
    None
}

/// `describe` for an `anyhow::Error` (whose chain starts at the wrapped error)
pub fn describe_anyhow(err: &anyhow::Error) -> Option<ErrorCode> {
    err.chain().find_map(|e| describe(e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;
    use std::path::PathBuf;

    #[test]
    fn known_errors_are_found_anywhere_in_the_chain() {
        let e = anyhow::Error::new(FsError::NoSpace(PathBuf::from("/x/a.flac"))).context("Converting a.flac");
        let c = describe_anyhow(&e).unwrap();
        assert_eq!(c.code, "fs.noSpace");
        assert_eq!(c.params["path"], "/x/a.flac");

        let e = anyhow::Error::new(MediaError::Fs(FsError::InUse(PathBuf::from("/y")))).context("Exporting");
        assert_eq!(describe_anyhow(&e).unwrap().code, "fs.inUse");

        let e: anyhow::Error = Err::<(), _>(MediaError::EncoderMissing {
            preset: "ogg".into(),
            tried: "libvorbis, vorbis".into(),
        })
        .context("ctx")
        .unwrap_err();
        let c = describe_anyhow(&e).unwrap();
        assert_eq!((c.code, c.params["preset"].as_str()), ("media.encoderMissing", "ogg"));

        let io = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        assert_eq!(
            describe_anyhow(&anyhow::Error::new(io)).unwrap().code,
            "fs.permissionDenied"
        );
        assert!(describe_anyhow(&anyhow::anyhow!("something else")).is_none());
    }

    #[test]
    fn every_code_is_listed() {
        use std::path::Path;
        let p = Path::new("/p");
        let all = [
            fs_code(&FsError::NotFound(p.into())),
            fs_code(&FsError::AlreadyExists(p.into())),
            fs_code(&FsError::PermissionDenied(p.into())),
            fs_code(&FsError::InUse(p.into())),
            fs_code(&FsError::NoSpace(p.into())),
            fs_code(&FsError::CrossDevice(p.into())),
            fs_code(&FsError::Conflict {
                path: p.into(),
                reason: "r".into(),
            }),
            fs_code(&FsError::Invalid("n".into())),
            fs_code(&FsError::Cancelled),
            fs_code(&FsError::TrashUnavailable {
                path: p.into(),
                reason: "r".into(),
            }),
            fs_code(&FsError::Mismatch(p.into())),
            fs_code(&FsError::Io {
                path: p.into(),
                source: std::io::Error::other("x"),
            }),
            media_code(&MediaError::FfmpegMissing),
            media_code(&MediaError::UnknownPreset("x".into())),
            media_code(&MediaError::EncoderMissing {
                preset: "x".into(),
                tried: "y".into(),
            }),
            media_code(&MediaError::Ffmpeg { detail: "d".into() }),
            media_code(&MediaError::Cancelled),
            describe(&crate::jobs::JobError::Busy(crate::jobs::JobKind::EditRender)).unwrap(),
        ];
        let mut codes: Vec<_> = all.iter().map(|c| c.code).collect();
        codes.sort();
        let mut listed = CODES.to_vec();
        listed.sort();
        assert_eq!(codes, listed);
    }
}
