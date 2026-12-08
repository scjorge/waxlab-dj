//! The run of a sync job: a parent job with one child per phase (M3U: the playlist files; Apple
//! Music: the tracks, then the playlists). A resumed run skips the finished phases and resumes
//! the stopped one; at the end the summary is kept in the destination's history.

use super::m3u::Phase;
use super::source::Source;
use super::store;
use super::tally::{ProblemCause, Tally};
use super::{source, Deps, DestinationKind, ExportDestination, ExportEvent, ExportRequest};
use crate::context::AppContext;
use crate::jobs::{JobToken, Ticket};
use crate::tooljobs::parent::ParentJob;
use crate::tooljobs::{JobLog, ToolJobStatus, ToolKind};

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// The phases of a destination type, in order
pub(super) fn phases(kind: DestinationKind) -> Vec<ToolKind> {
    match kind {
        DestinationKind::M3u => vec![ToolKind::ExportPlaylists],
        DestinationKind::AppleMusic => vec![ToolKind::ExportTracks, ToolKind::ExportPlaylists],
        DestinationKind::Backup => vec![ToolKind::ExportBackup],
    }
}

pub(super) fn spawn(
    ctx: &AppContext,
    ticket: Ticket,
    job_id: String,
    dest: ExportDestination,
    request: ExportRequest,
    deps: Deps,
) {
    let ctx = ctx.clone();
    crate::jobs::spawn_guarded(ctx.events.clone(), "Export", None, async move {
        let run = ticket.run().await;
        let token = run.token.clone();
        let inner = ctx.clone();
        let joined = tokio::task::spawn_blocking(move || {
            let mut parent = ParentJob::new(inner, job_id);
            sync(&mut parent, &token, &dest, &request, &deps);
        })
        .await;
        if let Err(e) = joined {
            log::error!("export sync ended unexpectedly: {e}");
            ctx.events.emit(crate::events::CommonEvent::error(anyhow::anyhow!(
                "The sync ended unexpectedly"
            )));
        }
        drop(run);
        ctx.events.emit(super::list(&ctx));
    });
}

fn finished(status: ToolJobStatus) -> bool {
    matches!(status, ToolJobStatus::Completed | ToolJobStatus::CompletedWithErrors)
}

fn sync(parent: &mut ParentJob, token: &JobToken, dest: &ExportDestination, request: &ExportRequest, deps: &Deps) {
    let ctx = parent.ctx.clone();
    let started_at = ctx
        .tool_jobs
        .with(|s| s.job(&parent.id))
        .flatten()
        .map(|j| j.created_at)
        .unwrap_or_else(now);
    let mut tally = Tally::default();
    let source = match source::load(&dest.selection) {
        // A backup mirrors folders: the library is not read
        _ if dest.kind == DestinationKind::Backup => Source::default(),
        Ok(s) => s,
        Err(e) => {
            log::warn!("export: the library could not be read: {e}");
            tally.fatal = Some(ProblemCause::WriteFailed);
            Source::default()
        }
    };
    for gone in &source.missing_choices {
        tally.problem(ProblemCause::ChoiceGone, gone, 1);
    }
    let before = store::items(&dest.id).unwrap_or_default();
    parent.publish();
    let mut stopped = false;
    let mut music_ids = Default::default();
    for (i, kind) in phases(dest.kind).into_iter().enumerate() {
        if tally.fatal.is_some() {
            break;
        }
        if token.is_stopped() {
            stopped = true;
            break;
        }
        let phase = i as u32 + 1;
        let earlier = parent.phase(phase);
        // A finished phase of a resumed run: the Music ids are read back for the next phase
        if earlier.as_ref().is_some_and(|c| finished(c.status)) {
            if kind == ToolKind::ExportTracks {
                music_ids = store::music_tracks(&dest.id)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(p, (id, _))| (p, id))
                    .collect();
            }
            continue;
        }
        let value = serde_json::to_value(request).unwrap_or_default();
        match &earlier {
            Some(child) => ctx.tool_jobs.arm_resume(kind, &child.job_id, value.clone()),
            None => ctx.tool_jobs.arm_phase(kind, &parent.id, phase),
        }
        let log = JobLog::begin(&ctx.tool_jobs, kind, &value);
        let stop = || token.is_stopped();
        let mut ph = Phase {
            log: &log,
            stop: &stop,
            tally: &mut tally,
            retry: &request.retry,
        };
        stopped = match (dest.kind, kind) {
            (DestinationKind::M3u, _) => match &dest.m3u {
                Some(opts) => super::m3u::sync(deps.fs.as_ref(), &dest.id, opts, &source, &before, &mut ph),
                None => false,
            },
            (DestinationKind::Backup, _) => match &dest.backup {
                Some(opts) => super::backup::sync(deps.fs.as_ref(), &dest.id, opts, request.confirm, &mut ph),
                None => false,
            },
            (DestinationKind::AppleMusic, k) => match (&deps.music, &dest.music) {
                (Some(music), Some(opts)) if k == ToolKind::ExportTracks => {
                    let (ids, s) =
                        super::music::tracks(music.as_ref(), &dest.id, opts, &source, request.full_check, &mut ph);
                    music_ids = ids;
                    s
                }
                (Some(music), Some(opts)) => super::music::playlists(
                    music.as_ref(),
                    &dest.id,
                    opts,
                    &source,
                    &before,
                    &mut music_ids,
                    &mut ph,
                ),
                _ => {
                    ph.tally.fatal = Some(ProblemCause::MusicNotInstalled);
                    false
                }
            },
        };
        log.finish(stopped);
        parent.publish();
        if stopped {
            break;
        }
    }
    let _ = store::update_items(&dest.id, &tally.set, &tally.removed_keys);
    let counts = [
        tally.created + tally.updated + tally.removed,
        tally.unchanged,
        tally.failed,
        tally.missing,
    ];
    let retry = !request.retry.is_empty();
    let summary = tally.summary(&parent.id, started_at, now(), stopped, retry);
    // The parent counts the items of all its phases: its total is what they went through
    let total: u64 = counts.iter().sum();
    let _ = ctx.tool_jobs.with(|s| s.set_total(&parent.id, total));
    parent.finish(stopped, counts);
    let _ = store::add_history(&dest.id, &summary);
    ctx.events.emit(
        ExportEvent::ExportDone {
            dest_id: dest.id.clone(),
            name: dest.name.clone(),
            summary,
        }
        .into(),
    );
}
