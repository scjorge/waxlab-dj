//! Exports as `EditRender` jobs: one at a time (a second is refused while one runs), stopped by
//! `stop_render`, with throttled `editRenderProgress` events. The done event always comes, also
//! when the job panics.

use super::{EditEvent, ExportRequest, JoinRequest, MixdownRequest, RenderOutcome, Watch};
use crate::context::AppContext;
use crate::jobs::{JobKind, Policy};
use serde_json::Value;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone)]
enum What {
    Export,
    Mixdown,
    Join(String),
}

impl What {
    fn done(&self, outcome: RenderOutcome) -> Value {
        match self {
            What::Export => EditEvent::EditExportDone(outcome),
            What::Mixdown => EditEvent::EditMixdownDone(outcome),
            What::Join(join_id) => EditEvent::EditJoinDone {
                join_id: join_id.clone(),
                outcome,
            },
        }
        .into()
    }
}

/// Export a clip in the background: `editRenderProgress`…, then `editExportDone`
pub fn start_export(ctx: &AppContext, req: ExportRequest) -> tokio::task::JoinHandle<()> {
    start(ctx, What::Export, move |ctx, watch| {
        super::export_with(ctx, &req, watch)
    })
}

/// Mix down in the background: `editRenderProgress`…, then `editMixdownDone`
pub fn start_mixdown(ctx: &AppContext, req: MixdownRequest) -> tokio::task::JoinHandle<()> {
    start(ctx, What::Mixdown, move |ctx, watch| {
        super::mixdown_with(ctx, &req, watch)
    })
}

/// Join clips in the background: `editRenderProgress`…, then `editJoinDone`
pub fn start_join(ctx: &AppContext, req: JoinRequest) -> tokio::task::JoinHandle<()> {
    start(ctx, What::Join(req.join_id.clone()), move |ctx, watch| {
        super::join_with(ctx, &req, watch)
    })
}

/// Stop the running export: the file being written is dropped, finished ones are kept
pub fn stop_render(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::EditRender);
}

/// Progress events at most this often (and always the last one)
const PROGRESS_EVERY: Duration = Duration::from_millis(200);

fn start<W>(ctx: &AppContext, what: What, work: W) -> tokio::task::JoinHandle<()>
where
    W: FnOnce(&AppContext, &Watch) -> Value + Send + 'static,
{
    let ticket = match ctx.jobs.begin(JobKind::EditRender, Policy::Exclusive) {
        Ok(t) => t,
        Err(e) => {
            ctx.events
                .emit(what.done(RenderOutcome::failure(&anyhow::Error::new(e), vec![])));
            return tokio::spawn(async {});
        }
    };
    let ctx = ctx.clone();
    let crashed = what.done(RenderOutcome::failure(&anyhow!("internal error (see the log)"), vec![]));
    crate::jobs::spawn_guarded(ctx.events.clone(), "Edit export", Some(crashed.clone()), async move {
        let run = ticket.run().await;
        let token = run.token.clone();
        let job_ctx = ctx.clone();
        let result = tokio::task::spawn_blocking(move || {
            let _awake = crate::power::KeepAwake::start();
            let last = Mutex::new(None::<Instant>);
            let progress = |p: f64| {
                let mut last = last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if p >= 1.0 || last.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
                    *last = Some(Instant::now());
                    job_ctx.events.emit(
                        EditEvent::EditRenderProgress {
                            progress: p.clamp(0.0, 1.0),
                        }
                        .into(),
                    );
                }
            };
            let cancel = || token.is_stopped();
            work(
                &job_ctx,
                &Watch {
                    cancel: &cancel,
                    progress: &progress,
                },
            )
        })
        .await;
        drop(run);
        ctx.events.emit(match result {
            Ok(done) => done,
            Err(e) => {
                error!("Edit export worker crashed: {e}");
                crashed
            }
        });
    })
}
