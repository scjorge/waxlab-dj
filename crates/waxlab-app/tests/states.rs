//! The context's process-wide state (task 3.22): one value per type, shared by the contexts of one
//! process (every connection), separate between test contexts.

use std::sync::atomic::{AtomicUsize, Ordering};
use waxlab_app::testing::TestApp;
use waxlab_app::Events;

#[derive(Default)]
struct Counter(AtomicUsize);

#[test]
fn one_value_per_type_shared_by_connections_separate_between_apps() {
    let app = TestApp::new();
    app.ctx.state::<Counter>().0.fetch_add(1, Ordering::SeqCst);
    // A connection's context (other events, same process) sees the same value
    let other_events: Events = app.ctx.events.clone();
    let connection = app.ctx.with_events(other_events);
    assert_eq!(connection.state::<Counter>().0.fetch_add(1, Ordering::SeqCst), 1);
    assert_eq!(app.ctx.state::<Counter>().0.load(Ordering::SeqCst), 2);
    // Another app starts empty
    assert_eq!(TestApp::new().ctx.state::<Counter>().0.load(Ordering::SeqCst), 0);
}

#[test]
fn stopping_tagging_without_a_run_is_harmless() {
    let app = TestApp::new();
    waxlab_app::autotag::stop(&app.ctx);
    assert!(app.events.events().is_empty());
}
