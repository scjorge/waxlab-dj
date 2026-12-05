//! Plugs `waxlab-ui` into the use cases of `waxlab-app` (refactor phase 3): one context per
//! process (jobs, name claims, the library database), with each connection's own events.

use std::sync::{Arc, OnceLock};
use waxlab_app::library::SqliteLibrary;
use waxlab_app::{AppContext, Events};

struct NoEvents;

impl waxlab_app::EventSink for NoEvents {
    fn emit(&self, _event: serde_json::Value) {}
}

/// Ports and jobs shared by every connection of this process
fn base() -> &'static AppContext {
    static BASE: OnceLock<AppContext> = OnceLock::new();
    BASE.get_or_init(|| AppContext::real(Arc::new(SqliteLibrary), Arc::new(NoEvents)))
}

/// The context for one websocket connection: its events go to that connection
pub(crate) fn for_connection(events: Events) -> AppContext {
    base().with_events(events)
}

/// On app exit: an idle detached transfer worker exits too
pub(crate) fn shutdown_transfers() {
    base().transfers.shutdown_if_idle();
}
