//! Rendering one export: the source graph, then the tail (gain, limiter, dither) and the encoder.
//! Normalizing takes two passes: the mix goes to a hidden 32-bit float temporary next to the
//! output, is measured, and is then encoded with the gain. Every write goes through the
//! `Transcoder` (temporary + atomic swap), so a failure or a stop never leaves a partial file, and
//! the measuring temporary is always removed.

use super::options::{self, ExportOptions, Normalize};
use crate::context::AppContext;
use anyhow::Error;
use std::path::Path;
use std::time::Duration;
use waxlab_media::presets::Encoding;
use waxlab_media::{Control, FfmpegJob, MediaResult};

/// What to render: inputs plus a `-filter_complex` graph whose result is labeled `[mix]`
pub(crate) struct Source {
    pub job: FfmpegJob,
    pub graph: String,
    /// Length of the result, for the progress
    pub seconds: f64,
}

/// How one file is written
pub(crate) struct Plan<'a> {
    pub opts: &'a ExportOptions,
    pub enc: &'a Encoding,
    /// Rate of the render (fitted to the encoder by `-ar`)
    pub rate: u32,
}

/// Stop and progress of a render (0.0 to 1.0)
pub struct Watch<'a> {
    pub cancel: &'a (dyn Fn() -> bool + Sync),
    pub progress: &'a (dyn Fn(f64) + Sync),
}

impl Watch<'_> {
    /// No stop, no progress (one-off calls and tests)
    pub fn none() -> Watch<'static> {
        Watch {
            cancel: &|| false,
            progress: &|_| {},
        }
    }
}

impl Plan<'_> {
    /// The rate actually written: the encoder may not take the one asked (MP3 at 96 kHz)
    fn out_rate(&self) -> u32 {
        self.enc.fit_rate(self.rate)
    }
}

fn with_graph(src: &Source, tail: &str) -> FfmpegJob {
    src.job
        .clone()
        .arg("-filter_complex")
        .arg(format!("{};[mix]{tail}[out]", src.graph))
        .args(["-map", "[out]"])
}

/// Render `src` to `out`. `before_commit` runs on the finished temporary (tags).
pub(crate) fn render(
    ctx: &AppContext,
    src: &Source,
    out: &Path,
    plan: &Plan,
    watch: &Watch,
    before_commit: &dyn Fn(&Path) -> MediaResult<()>,
) -> Result<(), Error> {
    let out_rate = plan.out_rate();
    let dither = options::dithers(plan.opts, plan.enc);
    let encode = options::output_args(plan.opts, plan.enc, plan.rate);
    let seconds = src.seconds.max(0.05);
    let share =
        |from: f64, part: f64| move |d: Duration| (watch.progress)(from + part * (d.as_secs_f64() / seconds).min(1.0));
    if plan.opts.normalize == Normalize::Off {
        // To the written rate first, so the dither is the last step before the encoder
        let tail = format!(
            "aresample={out_rate},{}",
            options::tail_filters(None, None, out_rate, dither)
        );
        let job = with_graph(src, &tail).args(encode.iter());
        let progress = share(0.0, 1.0);
        let ctl = Control {
            cancel: Some(watch.cancel),
            progress: Some(&progress),
        };
        ctx.media.transcode_with(&job, out, &ctl, before_commit)?;
        return Ok(());
    }

    // Pass 1: the mix as it is, measured
    let measured = waxlab_fs::ops::temp_path_keeping_ext(&out.with_extension("wav"))?;
    let result = (|| -> Result<(), Error> {
        let rate = out_rate.to_string();
        let mut job = with_graph(src, "anull").args(["-vn", "-c:a", "pcm_f32le", "-ar", &rate]);
        // Measured as it will be written: a mono downmix is quieter than the stereo mix
        if plan.opts.mono {
            job = job.args(["-ac", "1"]);
        }
        let progress = share(0.0, 0.5);
        let ctl = Control {
            cancel: Some(watch.cancel),
            progress: Some(&progress),
        };
        ctx.media.transcode(&job, &measured, &ctl)?;
        let level = ctx.media.measure(&measured)?;
        let (gain, limit) = options::normalize_gain(plan.opts.normalize, &level);

        // Pass 2: the gain, the limiter and the encoder
        let job = FfmpegJob::new()
            .input(&measured)
            .arg("-af")
            .arg(options::tail_filters(gain, limit, out_rate, dither))
            .args(encode.iter());
        let progress = share(0.5, 0.5);
        let ctl = Control {
            cancel: Some(watch.cancel),
            progress: Some(&progress),
        };
        ctx.media.transcode_with(&job, out, &ctl, before_commit)?;
        Ok(())
    })();
    if ctx.fs.symlink_metadata(&measured).is_ok() {
        if let Err(e) = waxlab_fs::remove_temp_file(ctx.fs.as_ref(), &measured) {
            warn!("Could not remove the measuring temporary: {e}");
        }
    }
    result
}
