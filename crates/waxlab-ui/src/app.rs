//! Plugs `waxlab-ui` into the use cases of `waxlab-app` (refactor phase 3): one context per
//! process (jobs, name claims, the library database), with each connection's own events.

use std::sync::{Arc, OnceLock};
use waxlab_app::library::SqliteLibrary;
use waxlab_app::transfer::Transfers;
use waxlab_app::{AppContext, Events};

struct NoEvents;

impl waxlab_app::EventSink for NoEvents {
    fn emit(&self, _event: serde_json::Value) {}
}

static TRANSFERS: OnceLock<Arc<Transfers>> = OnceLock::new();

/// Ports and jobs shared by every connection of this process
pub(crate) fn base() -> &'static AppContext {
    static BASE: OnceLock<AppContext> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut ctx = AppContext::real(Arc::new(SqliteLibrary), Arc::new(NoEvents));
        if let Some(t) = TRANSFERS.get() {
            ctx.transfers = t.clone();
        }
        ctx
    })
}

/// Use these transfers instead of the default (which starts the detached worker, the current
/// executable). Call before the first connection; false if too late.
pub fn use_transfers(transfers: Arc<Transfers>) -> bool {
    let ours = transfers.clone();
    TRANSFERS.set(transfers).is_ok() && Arc::ptr_eq(&base().transfers, &ours)
}

/// The transfers every connection uses
pub fn transfers() -> Arc<Transfers> {
    base().transfers.clone()
}

/// The context for one websocket connection: its events go to that connection
pub(crate) fn for_connection(events: Events) -> AppContext {
    base().with_events(events)
}

/// On app exit: an idle detached transfer worker exits too
pub(crate) fn shutdown_transfers() {
    base().transfers.shutdown_if_idle();
}
