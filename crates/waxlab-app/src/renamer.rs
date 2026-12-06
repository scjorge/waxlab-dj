//! Renamer (task 3.7): template syntax help, preview and the rename job. Naming rules and the
//! safe rename itself live in `waxlab-renamer` (which goes through `waxlab-fs`).
//!
//! Job events: `renamerLoading {loaded}` while reading tags, `renamerStart {files}`,
//! `renamerProgress {done, total, outcome}` (every failure, others at most every 150 ms),
//! `renamerDone {stopped, results}` (or `{error, results: []}`).

use crate::context::AppContext;
use crate::jobs::{JobKind, Policy, Ticket};
use anyhow::Error;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use waxlab_autotag::AudioFileInfoImpl;
use waxlab_renamer::ac::{Autocomplete, SymbolDoc};
use waxlab_renamer::{RenameOutcome, RenameState, Renamer, RenamerConfig, TemplateParser};
use waxlab_tagger::AudioFileInfo;

/// Renamer events
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum RenamerEvent {
    RenamerSyntaxHighlight {
        html: String,
    },
    RenamerAutocomplete {
        suggestions: Vec<SymbolDoc>,
        offset: usize,
    },
    /// The new names of the first files, `[from, to]`
    RenamerPreview {
        files: Vec<(PathBuf, PathBuf)>,
    },
    /// Tags read so far (before the renaming starts)
    RenamerLoading {
        loaded: usize,
    },
    RenamerStart {
        files: usize,
    },
    RenamerProgress {
        done: usize,
        total: usize,
        outcome: RenameOutcome,
    },
    /// The end: `error` when the names couldn't be generated
    RenamerDone {
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        stopped: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[ts(optional)]
        error: Option<String>,
        results: Vec<RenameOutcome>,
    },
}

crate::event_value!(RenamerEvent);

/// `renamerSyntaxHighlight {html}`
pub fn highlight_reply(template: &str) -> Value {
    RenamerEvent::RenamerSyntaxHighlight {
        html: highlight(template),
    }
    .into()
}

/// `renamerPreview {files}`
pub fn preview_reply(config: &RenamerConfig, files: Option<Vec<PathBuf>>) -> Value {
    RenamerEvent::RenamerPreview {
        files: preview(config, files),
    }
    .into()
}

/// The template with syntax highlighting, as HTML
pub fn highlight(template: &str) -> String {
    Renamer::new(TemplateParser::parse(template)).generate_html(template)
}

/// `renamerAutocomplete {suggestions, offset}` for the cursor at the end of `template`
pub fn autocomplete(template: &str) -> Value {
    let ac = Autocomplete::parse(template);
    RenamerEvent::RenamerAutocomplete {
        suggestions: ac.suggest_html(),
        offset: ac.suggestion_offset(),
    }
    .into()
}

fn playlist_files(config: &RenamerConfig, files: Option<Vec<PathBuf>>) -> Option<Vec<PathBuf>> {
    files.or_else(|| crate::scan::is_m3u_file(&config.path).then(|| crate::scan::m3u_audio_files(&config.path)))
}

/// Every file's new name, without renaming (CLI `--preview`)
pub fn plan(config: &RenamerConfig) -> Result<Vec<(PathBuf, PathBuf)>, Error> {
    plan_files(config, None)
}

/// [`plan`] for these files (a standardize simulation); a file whose tags can't be read is left out
pub fn plan_files(config: &RenamerConfig, files: Option<Vec<PathBuf>>) -> Result<Vec<(PathBuf, PathBuf)>, Error> {
    let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
    match playlist_files(config, files) {
        Some(list) => renamer.generate(list.iter().map(|p| AudioFileInfo::load_file(p, None, None)), config),
        None => renamer.generate(
            AudioFileInfo::load_files_iter(&config.path, config.subfolders, None, None),
            config,
        ),
    }
}

/// The new names of the first 3 files, without renaming
pub fn preview(config: &RenamerConfig, files: Option<Vec<PathBuf>>) -> Vec<(PathBuf, PathBuf)> {
    let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
    let generated = match playlist_files(config, files) {
        Some(list) => renamer.generate(
            list.into_iter()
                .take(3)
                .map(|p| AudioFileInfo::load_file(&p, None, None)),
            config,
        ),
        None => renamer.generate(
            AudioFileInfo::load_files_iter(&config.path, config.subfolders, None, None).take(3),
            config,
        ),
    };
    generated.unwrap_or_default()
}

pub fn start(ctx: &AppContext, config: RenamerConfig, files: Option<Vec<PathBuf>>) -> tokio::task::JoinHandle<()> {
    let ticket = ctx.jobs.begin(JobKind::Renamer, Policy::Restart);
    let ctx = ctx.clone();
    let done = RenamerEvent::RenamerDone {
        stopped: None,
        error: Some("internal error (see the log)".to_string()),
        results: vec![],
    };
    crate::jobs::spawn_guarded(ctx.events.clone(), "The renamer", Some(done.into()), async move {
        match ticket {
            Ok(t) => run(ctx, t, config, files).await,
            Err(e) => log::error!("renamer: {e}"),
        }
    })
}

pub fn stop(ctx: &AppContext) {
    ctx.jobs.stop(JobKind::Renamer);
}

pub async fn run(ctx: AppContext, ticket: Ticket, config: RenamerConfig, files: Option<Vec<PathBuf>>) {
    let run = ticket.run().await;
    let token = run.token.clone();
    // Reading tags + moving thousands of files takes long: off the async threads
    let _ = tokio::task::spawn_blocking(move || rename_all(&ctx, &token, &config, files)).await;
    drop(run);
}

fn rename_all(ctx: &AppContext, stop: &crate::jobs::JobToken, config: &RenamerConfig, files: Option<Vec<PathBuf>>) {
    let events = &ctx.events;
    let request = serde_json::json!({ "config": config, "files": &files });
    let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
    let mut last_emit = Instant::now();
    let mut loaded = 0usize;
    let mut on_loaded = |r: Result<AudioFileInfo, anyhow::Error>| {
        loaded += 1;
        if last_emit.elapsed() >= Duration::from_millis(200) {
            last_emit = Instant::now();
            events.emit(RenamerEvent::RenamerLoading { loaded }.into());
        }
        r
    };
    let log = crate::tooljobs::JobLog::begin(&ctx.tool_jobs, crate::tooljobs::ToolKind::Renamer, &request);
    // A resumed job skips the files it already renamed (or tried): they are not at their old path
    let listed = playlist_files(config, files).map(|l| log.remaining(l));
    let generated = match listed.clone() {
        Some(list) => renamer.generate(
            list.into_iter()
                .take_while(|_| !stop.is_stopped())
                .map(|p| AudioFileInfo::load_file(&p, None, None))
                .map(&mut on_loaded),
            config,
        ),
        None => renamer.generate(
            AudioFileInfo::load_files_iter(&config.path, config.subfolders, None, None)
                .take_while(|_| !stop.is_stopped())
                .map(&mut on_loaded),
            config,
        ),
    };
    let pairs = match generated {
        Ok(p) => p
            .into_iter()
            .filter(|(from, _)| !log.is_logged(from))
            .collect::<Vec<_>>(),
        Err(e) => {
            events.emit(
                RenamerEvent::RenamerDone {
                    stopped: None,
                    error: Some(e.to_string()),
                    results: vec![],
                }
                .into(),
            );
            log.abandon();
            return;
        }
    };
    if stop.is_stopped() {
        events.emit(
            RenamerEvent::RenamerDone {
                stopped: Some(true),
                error: None,
                results: vec![],
            }
            .into(),
        );
        log.abandon();
        return;
    }
    // Listed files whose tags could not be read (gone, unreadable) are results too, not skipped
    // in silence
    let named: std::collections::HashSet<&PathBuf> = pairs.iter().map(|(from, _)| from).collect();
    let unreadable: Vec<PathBuf> = listed
        .unwrap_or_default()
        .into_iter()
        .filter(|f| !named.contains(f))
        .collect();
    let total = pairs.len() + unreadable.len();
    events.emit(RenamerEvent::RenamerStart { files: total }.into());
    log.set_total(total);
    for f in &unreadable {
        let state = crate::tooljobs::record::failure(ctx.fs.as_ref(), f);
        log.file(f, state, Some("tags could not be read".to_string()), None);
    }

    let mut processed = 0usize;
    let mut last_emit = Instant::now();
    let results = renamer.rename_with(
        &pairs,
        config,
        || stop.is_stopped(),
        |o| {
            log.renamer(ctx.fs.as_ref(), o);
            processed += 1;
            if o.state == RenameState::Failed || last_emit.elapsed() >= Duration::from_millis(150) {
                last_emit = Instant::now();
                events.emit(
                    RenamerEvent::RenamerProgress {
                        done: processed,
                        total,
                        outcome: o.clone(),
                    }
                    .into(),
                );
            }
        },
    );
    log.finish(stop.is_stopped());
    // The library follows only files that were really renamed / copied
    for o in results.iter().filter(|o| o.state == RenameState::Done) {
        ctx.library.file_moved(&o.from, &o.to, config.copy);
    }
    events.emit(
        RenamerEvent::RenamerDone {
            stopped: Some(stop.is_stopped()),
            error: None,
            results,
        }
        .into(),
    );
}
