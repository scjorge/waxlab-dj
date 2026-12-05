//! Renamer (task 3.7): template syntax help, preview and the rename job. Naming rules and the
//! safe rename itself live in `waxlab-renamer` (which goes through `waxlab-fs`).
//!
//! Job events: `renamerLoading {loaded}` while reading tags, `renamerStart {files}`,
//! `renamerProgress {done, total, outcome}` (every failure, others at most every 150 ms),
//! `renamerDone {stopped, results}` (or `{error, results: []}`).

use crate::context::AppContext;
use crate::jobs::{JobKind, Policy, Ticket};
use anyhow::Error;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use waxlab_autotag::AudioFileInfoImpl;
use waxlab_renamer::ac::Autocomplete;
use waxlab_renamer::{RenameState, Renamer, RenamerConfig, TemplateParser};
use waxlab_tagger::AudioFileInfo;

/// The template with syntax highlighting, as HTML
pub fn highlight(template: &str) -> String {
    Renamer::new(TemplateParser::parse(template)).generate_html(template)
}

/// `{suggestions, offset}` for the cursor at the end of `template`
pub fn autocomplete(template: &str) -> Value {
    let ac = Autocomplete::parse(template);
    json!({ "suggestions": ac.suggest_html(), "offset": ac.suggestion_offset() })
}

fn playlist_files(config: &RenamerConfig, files: Option<Vec<PathBuf>>) -> Option<Vec<PathBuf>> {
    files.or_else(|| crate::scan::is_m3u_file(&config.path).then(|| crate::scan::m3u_audio_files(&config.path)))
}

/// Every file's new name, without renaming (CLI `--preview`)
pub fn plan(config: &RenamerConfig) -> Result<Vec<(PathBuf, PathBuf)>, Error> {
    let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
    match playlist_files(config, None) {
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
    tokio::spawn(async move {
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
    let mut renamer = Renamer::new(TemplateParser::parse(&config.template));
    let mut last_emit = Instant::now();
    let mut loaded = 0usize;
    let mut on_loaded = |r: Result<AudioFileInfo, anyhow::Error>| {
        loaded += 1;
        if last_emit.elapsed() >= Duration::from_millis(200) {
            last_emit = Instant::now();
            events.emit(json!({ "action": "renamerLoading", "loaded": loaded }));
        }
        r
    };
    let generated = match playlist_files(config, files) {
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
        Ok(p) => p,
        Err(e) => {
            events.emit(json!({ "action": "renamerDone", "error": e.to_string(), "results": [] }));
            return;
        }
    };
    if stop.is_stopped() {
        events.emit(json!({ "action": "renamerDone", "stopped": true, "results": [] }));
        return;
    }
    let total = pairs.len();
    events.emit(json!({ "action": "renamerStart", "files": total }));

    let mut processed = 0usize;
    let mut last_emit = Instant::now();
    let results = renamer.rename_with(
        &pairs,
        config,
        || stop.is_stopped(),
        |o| {
            processed += 1;
            if o.state == RenameState::Failed || last_emit.elapsed() >= Duration::from_millis(150) {
                last_emit = Instant::now();
                events.emit(json!({ "action": "renamerProgress", "done": processed, "total": total, "outcome": o }));
            }
        },
    );
    // The library follows only files that were really renamed / copied
    for o in results.iter().filter(|o| o.state == RenameState::Done) {
        ctx.library.file_moved(&o.from, &o.to, config.copy);
    }
    events.emit(json!({ "action": "renamerDone", "stopped": stop.is_stopped(), "results": results }));
}
