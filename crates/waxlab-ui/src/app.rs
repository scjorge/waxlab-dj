//! Adapters that plug `waxlab-ui` into the use cases of `waxlab-app` (refactor phase 3).
//!
//! The library repository wraps the current SQLite database (`similarity::db`); task 3.12 moves the
//! database itself behind it.

use std::path::Path;
use std::sync::{Arc, OnceLock};
use waxlab_app::{AppContext, Events, LibraryRepo};

/// The library database of the app
pub(crate) struct UiLibrary;

impl LibraryRepo for UiLibrary {
    fn file_moved(&self, old: &Path, new: &Path, keep_old: bool) {
        let _ = waxlab_app::similarity::db::with_db(|db| {
            db.on_file_moved_or_converted(old, new, keep_old);
            Ok(())
        });
    }

    fn paths_moved(&self, pairs: &[(String, String)]) {
        if pairs.is_empty() {
            return;
        }
        let _ = waxlab_app::similarity::db::with_db(|db| {
            db.sync_paths_moved(pairs);
            Ok(())
        });
        waxlab_app::similarity::search::invalidate_vector_cache();
    }

    fn files_deleted(&self, paths: &[String]) {
        if paths.is_empty() {
            return;
        }
        let _ = waxlab_app::similarity::db::with_db(|db| {
            db.on_files_deleted(paths);
            Ok(())
        });
        waxlab_app::similarity::search::invalidate_vector_cache();
    }

    fn tags_updated(&self, path: &Path) {
        let _ = waxlab_app::similarity::db::with_db(|db| {
            db.on_track_tags_updated(path);
            Ok(())
        });
    }
}

struct NoEvents;

impl waxlab_app::EventSink for NoEvents {
    fn emit(&self, _event: serde_json::Value) {}
}

/// Ports and jobs shared by every connection of this process
fn base() -> &'static AppContext {
    static BASE: OnceLock<AppContext> = OnceLock::new();
    BASE.get_or_init(|| AppContext::real(Arc::new(UiLibrary), Arc::new(NoEvents)))
}

/// The context for one websocket connection: its events go to that connection
pub(crate) fn for_connection(events: Events) -> AppContext {
    base().with_events(events)
}
