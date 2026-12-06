//! JobRunner: stop during a run, start while stopping, two simultaneous runs, old generations.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use waxlab_app::{run_pool, JobError, JobKind, JobRunner, Policy};

const K: JobKind = JobKind::Other("test");

/// A worker that runs until stopped or `ms` elapsed, counting how many are active at once
fn slow_worker(
    active: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    ms: u64,
) -> impl Fn(u32, &waxlab_app::JobToken) -> u32 {
    move |i, t| {
        let now = active.fetch_add(1, Ordering::SeqCst) + 1;
        peak.fetch_max(now, Ordering::SeqCst);
        let end = std::time::Instant::now() + Duration::from_millis(ms);
        while std::time::Instant::now() < end && !t.is_stopped() {
            std::thread::sleep(Duration::from_millis(2));
        }
        active.fetch_sub(1, Ordering::SeqCst);
        i
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pool_runs_everything_with_bounded_workers() {
    let jobs = JobRunner::new();
    let run = jobs.begin(K, Policy::Restart).unwrap().run().await;
    let (active, peak) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let mut got = vec![];
    let out = run_pool(
        0..10u32,
        3,
        &run.token,
        slow_worker(active.clone(), peak.clone(), 5),
        |r| got.push(r),
    )
    .await;
    got.sort();
    assert_eq!(got, (0..10).collect::<Vec<_>>());
    assert_eq!((out.finished, out.skipped, out.stopped), (10, 0, false));
    assert!(peak.load(Ordering::SeqCst) <= 3);
    assert_eq!(active.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_during_run_drains_in_flight_work_and_starts_nothing_new() {
    let jobs = Arc::new(JobRunner::new());
    let run = jobs.begin(K, Policy::Restart).unwrap().run().await;
    let (active, peak) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
    let stopper = {
        let jobs = jobs.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            jobs.stop(K);
        })
    };
    let mut results = 0;
    let out = run_pool(
        0..100u32,
        2,
        &run.token,
        slow_worker(active.clone(), peak, 10_000),
        |_| results += 1,
    )
    .await;
    stopper.await.unwrap();
    assert!(out.stopped);
    assert_eq!(out.finished, 2, "the two in flight were drained and reported");
    assert_eq!(results, 2);
    assert_eq!(out.skipped, 98);
    assert_eq!(active.load(Ordering::SeqCst), 0, "nothing still running after return");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_before_the_run_starts_is_not_lost() {
    // Stop arrives while the handler is still scanning folders
    let jobs = JobRunner::new();
    let ticket = jobs.begin(K, Policy::Restart).unwrap();
    jobs.stop(K);
    let run = ticket.run().await;
    assert!(run.token.is_stopped());
    let out = run_pool(0..5u32, 2, &run.token, |i, _| i, |_| {}).await;
    assert_eq!((out.finished, out.skipped), (0, 5));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn restart_stops_the_old_run_and_waits_for_it_to_drain() {
    let jobs = Arc::new(JobRunner::new());
    let order = Arc::new(Mutex::new(Vec::<&str>::new()));
    let first = jobs.begin(K, Policy::Restart).unwrap().run().await;
    let old_token = first.token.clone();
    let o = order.clone();
    let old = tokio::spawn(async move {
        while !first.token.is_stopped() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        // Cleaning up after the stop takes a while
        tokio::time::sleep(Duration::from_millis(50)).await;
        o.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push("old drained");
        drop(first);
    });
    // Start again while the first is running
    let second = jobs.begin(K, Policy::Restart).unwrap();
    assert!(old_token.is_stopped(), "begin stops the previous run");
    assert!(!second.token().is_stopped());
    assert!(!old_token.is_current() && second.token().is_current());
    let run2 = second.run().await;
    order
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .push("new started");
    old.await.unwrap();
    assert_eq!(
        *order.lock().unwrap_or_else(std::sync::PoisonError::into_inner),
        ["old drained", "new started"]
    );
    assert!(!run2.token.is_stopped());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn exclusive_refuses_a_second_run_until_the_first_ends() {
    let jobs = JobRunner::new();
    let a = jobs.begin(K, Policy::Exclusive).unwrap();
    assert_eq!(
        jobs.begin(K, Policy::Exclusive).err().map(|e| e.to_string()),
        Some(JobError::Busy(K).to_string())
    );
    assert!(jobs.is_running(K));
    let run = a.run().await;
    assert!(jobs.begin(K, Policy::Exclusive).is_err());
    drop(run);
    assert!(!jobs.is_running(K));
    assert!(jobs.begin(K, Policy::Exclusive).is_ok());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn kinds_are_independent() {
    let jobs = JobRunner::new();
    let a = jobs.begin(JobKind::Converter, Policy::Exclusive).unwrap();
    let b = jobs.begin(JobKind::Loudness, Policy::Exclusive).unwrap();
    jobs.stop(JobKind::Converter);
    assert!(a.token().is_stopped() && !b.token().is_stopped());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn old_generation_results_are_recognised() {
    // A lookup that every request restarts: a slow old one must not overwrite the new one
    let jobs = JobRunner::new();
    let g1 = jobs
        .begin(JobKind::Other("lookup"), Policy::Restart)
        .unwrap()
        .token()
        .clone();
    let g2 = jobs
        .begin(JobKind::Other("lookup"), Policy::Restart)
        .unwrap()
        .token()
        .clone();
    assert!(g2.generation() > g1.generation());
    assert!(!g1.is_current() && g2.is_current());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stop_and_drain_returns_once_nothing_runs() {
    let jobs = Arc::new(JobRunner::new());
    let run = jobs.begin(K, Policy::Restart).unwrap().run().await;
    let done = Arc::new(AtomicUsize::new(0));
    let d = done.clone();
    tokio::spawn(async move {
        while !run.token.is_stopped() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        tokio::time::sleep(Duration::from_millis(30)).await;
        d.store(1, Ordering::SeqCst);
        drop(run);
    });
    jobs.stop_and_drain(K).await;
    assert_eq!(done.load(Ordering::SeqCst), 1);
    assert!(!jobs.is_running(K));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_panicking_worker_is_counted_and_the_batch_goes_on() {
    let jobs = JobRunner::new();
    let run = jobs.begin(K, Policy::Restart).unwrap().run().await;
    let mut ok = 0;
    let out = run_pool(
        0..4u32,
        2,
        &run.token,
        |i, _| {
            if i == 1 {
                panic!("boom");
            }
            i
        },
        |_| ok += 1,
    )
    .await;
    assert_eq!((out.finished, out.panicked, ok), (3, 1, 3));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn r028_runs_take_the_slot_in_the_order_they_began() {
    // Two Starts in a row: even when the newer task asks for the slot first, the older (stopped)
    // run goes first, so its "done, stopped" can never arrive after the new run's result
    let jobs = JobRunner::new();
    let order = Arc::new(Mutex::new(Vec::new()));
    let first = jobs.begin(JobKind::Converter, Policy::Restart).unwrap();
    let second = jobs.begin(JobKind::Converter, Policy::Restart).unwrap();
    let o = order.clone();
    let newer = tokio::spawn(async move {
        let run = second.run().await;
        o.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(("second", run.token.is_stopped()));
    });
    tokio::time::sleep(Duration::from_millis(50)).await;
    let o = order.clone();
    let older = tokio::spawn(async move {
        let run = first.run().await;
        o.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(("first", run.token.is_stopped()));
        tokio::time::sleep(Duration::from_millis(20)).await;
    });
    older.await.unwrap();
    newer.await.unwrap();
    assert_eq!(
        *order.lock().unwrap_or_else(std::sync::PoisonError::into_inner),
        [("first", true), ("second", false)]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_ticket_dropped_without_running_does_not_block_the_next() {
    let jobs = JobRunner::new();
    let a = jobs.begin(JobKind::Other("lookup"), Policy::Restart).unwrap();
    let b = jobs.begin(JobKind::Other("lookup"), Policy::Restart).unwrap();
    let c = jobs.begin(JobKind::Other("lookup"), Policy::Restart).unwrap();
    drop(b);
    drop(a);
    let run = tokio::time::timeout(Duration::from_secs(2), c.run()).await;
    assert!(run.is_ok(), "the slot passed on");
}

/// 5.6: the log names each run by kind and generation, so its lines can be told apart
#[test]
fn each_run_has_a_label_for_the_log() {
    let jobs = JobRunner::new();
    let a = jobs.begin(JobKind::Converter, Policy::Restart).unwrap();
    let b = jobs.begin(JobKind::Converter, Policy::Restart).unwrap();
    let c = jobs.begin(JobKind::Other("probe"), Policy::Restart).unwrap();
    assert_eq!(a.token().label(), "Converter#1");
    assert_eq!(b.token().label(), "Converter#2");
    assert_eq!(c.token().label(), "probe#1");
}
