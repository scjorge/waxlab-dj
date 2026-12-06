use super::*;
use std::sync::Arc;
use std::time::Instant;
use waxlab_test_support::TestDir;

fn item(seq: i64, state: ItemState, path: &str) -> NewItem {
    NewItem {
        seq,
        state,
        path: path.to_string(),
        message: None,
        output: None,
    }
}

fn store(dir: &TestDir) -> ToolJobStore {
    ToolJobStore::open_at(dir.path()).unwrap()
}

fn page(s: &ToolJobStore, id: &str, q: ItemQuery) -> Vec<ToolJobItem> {
    s.items_page(id, &q).unwrap()
}

fn seqs(items: &[ToolJobItem]) -> Vec<i64> {
    items.iter().map(|i| i.seq).collect()
}

#[test]
fn counts_grow_with_the_rows_and_pages_follow_the_order() {
    let dir = TestDir::new("tooljobs_counts");
    let mut s = store(&dir);
    let id = s
        .create_job(ToolKind::Converter, &serde_json::json!({"format": "mp3"}))
        .unwrap();
    s.set_total(&id, 5).unwrap();
    s.append_items(
        &id,
        &[
            item(0, ItemState::Done, "/m/a.flac"),
            item(1, ItemState::Failed, "/m/b.flac"),
            item(2, ItemState::Skipped, "/m/c.flac"),
        ],
    )
    .unwrap();
    s.append_items(
        &id,
        &[
            item(3, ItemState::Missing, "/m/d.flac"),
            item(4, ItemState::Done, "/m/e.flac"),
        ],
    )
    .unwrap();
    let job = s.job(&id).unwrap().unwrap();
    assert_eq!(job.status, ToolJobStatus::Running);
    assert_eq!(
        (job.total, job.done, job.skipped, job.failed, job.missing),
        (5, 2, 1, 1, 1)
    );
    assert_eq!(s.request(&id).unwrap(), Some(serde_json::json!({"format": "mp3"})));

    let first = page(
        &s,
        &id,
        ItemQuery {
            limit: 2,
            ..Default::default()
        },
    );
    assert_eq!(seqs(&first), [0, 1]);
    let next = page(
        &s,
        &id,
        ItemQuery {
            limit: 2,
            after_seq: Some(1),
            ..Default::default()
        },
    );
    assert_eq!(seqs(&next), [2, 3]);
    let last = page(
        &s,
        &id,
        ItemQuery {
            limit: 2,
            after_seq: Some(3),
            ..Default::default()
        },
    );
    assert_eq!(seqs(&last), [4]);
    let done = page(
        &s,
        &id,
        ItemQuery {
            state: Some(ItemState::Done),
            limit: 10,
            ..Default::default()
        },
    );
    assert_eq!(seqs(&done), [0, 4]);
}

#[test]
fn search_looks_in_the_file_name_and_takes_wildcards_literally() {
    let dir = TestDir::new("tooljobs_search");
    let mut s = store(&dir);
    let id = s.create_job(ToolKind::Renamer, &serde_json::Value::Null).unwrap();
    s.append_items(
        &id,
        &[
            item(0, ItemState::Done, "/Music/Daft Punk - One More Time.mp3"),
            item(1, ItemState::Done, "/one/elsewhere.mp3"),
            item(2, ItemState::Done, "/m/100%_pure.mp3"),
            item(3, ItemState::Done, "/m/1000 pure.mp3"),
        ],
    )
    .unwrap();
    let q = |text: &str| {
        seqs(&page(
            &s,
            &id,
            ItemQuery {
                search: Some(text.into()),
                limit: 10,
                ..Default::default()
            },
        ))
    };
    // The folder is not searched, and case does not matter
    assert_eq!(q("ONE"), [0]);
    // `%` and `_` are characters, not wildcards
    assert_eq!(q("100%_"), [2]);
    assert_eq!(q("  "), [0, 1, 2, 3]);
}

#[test]
fn finishing_sets_the_status_from_the_counts() {
    let dir = TestDir::new("tooljobs_finish");
    let mut s = store(&dir);
    let ok = s.create_job(ToolKind::Loudness, &serde_json::Value::Null).unwrap();
    s.append_items(
        &ok,
        &[item(0, ItemState::Done, "/a"), item(1, ItemState::Skipped, "/b")],
    )
    .unwrap();
    s.finish_job(&ok, false).unwrap();
    let errors = s.create_job(ToolKind::Loudness, &serde_json::Value::Null).unwrap();
    s.append_items(&errors, &[item(0, ItemState::Missing, "/a")]).unwrap();
    s.finish_job(&errors, false).unwrap();
    let stopped = s.create_job(ToolKind::Loudness, &serde_json::Value::Null).unwrap();
    s.append_items(&stopped, &[item(0, ItemState::Failed, "/a")]).unwrap();
    s.finish_job(&stopped, true).unwrap();
    let status = |id: &str| s.job(id).unwrap().unwrap().status;
    assert_eq!(status(&ok), ToolJobStatus::Completed);
    assert_eq!(status(&errors), ToolJobStatus::CompletedWithErrors);
    assert_eq!(status(&stopped), ToolJobStatus::Stopped);
    assert!(s.job(&ok).unwrap().unwrap().finished_at.is_some());
}

#[test]
fn a_job_left_running_by_a_dead_process_is_interrupted_on_open() {
    let dir = TestDir::new("tooljobs_stale");
    let id = store(&dir)
        .create_job(ToolKind::Analyzer, &serde_json::Value::Null)
        .unwrap();
    let jobs = ToolJobs::at(dir.path());
    let status = jobs.with(|s| s.job(&id)).flatten().map(|j| j.status);
    assert_eq!(status, Some(ToolJobStatus::Interrupted));
}

#[test]
fn clearing_a_job_deletes_its_rows_but_a_running_one_is_refused() {
    let dir = TestDir::new("tooljobs_clear");
    let mut s = store(&dir);
    let running = s.create_job(ToolKind::Repair, &serde_json::Value::Null).unwrap();
    s.append_items(&running, &[item(0, ItemState::Done, "/a")]).unwrap();
    assert!(matches!(s.delete_job(&running), Err(StoreError::Running)));

    let done = s.create_job(ToolKind::Repair, &serde_json::Value::Null).unwrap();
    s.append_items(
        &done,
        &[item(0, ItemState::Done, "/a"), item(1, ItemState::Failed, "/b")],
    )
    .unwrap();
    s.finish_job(&done, false).unwrap();
    s.delete_job(&done).unwrap();
    assert!(s.job(&done).unwrap().is_none());
    assert!(
        page(
            &s,
            &done,
            ItemQuery {
                limit: 10,
                ..Default::default()
            }
        )
        .is_empty(),
        "rows go with the job"
    );

    let other = s.create_job(ToolKind::Repair, &serde_json::Value::Null).unwrap();
    s.append_items(&other, &[item(0, ItemState::Done, "/a")]).unwrap();
    s.finish_job(&other, true).unwrap();
    assert_eq!(s.clear_finished().unwrap(), vec![other.clone()]);
    assert!(page(
        &s,
        &other,
        ItemQuery {
            limit: 10,
            ..Default::default()
        }
    )
    .is_empty());
    assert_eq!(s.list_jobs(10).unwrap().len(), 1, "the running job stays");
    assert_eq!(
        page(
            &s,
            &running,
            ItemQuery {
                limit: 10,
                ..Default::default()
            }
        )
        .len(),
        1
    );
}

#[test]
fn pruning_trims_older_jobs_to_their_failures_then_removes_them() {
    let dir = TestDir::new("tooljobs_prune");
    let mut s = store(&dir);
    let mut ids = vec![];
    for _ in 0..4 {
        let id = s.create_job(ToolKind::Converter, &serde_json::Value::Null).unwrap();
        s.append_items(
            &id,
            &[
                item(0, ItemState::Done, "/a"),
                item(1, ItemState::Failed, "/b"),
                item(2, ItemState::Missing, "/c"),
            ],
        )
        .unwrap();
        s.finish_job(&id, false).unwrap();
        ids.push(id);
    }
    // Same second: the insertion order decides which is newest
    let keep = Retention {
        days: 30,
        keep_full: 1,
        max_jobs: 3,
    };
    let removed = s.prune(keep, now_sec()).unwrap();
    assert_eq!(removed, vec![ids[0].clone()], "the oldest beyond max_jobs");
    let rows = |id: &str| {
        page(
            &s,
            id,
            ItemQuery {
                limit: 10,
                ..Default::default()
            },
        )
        .len()
    };
    assert_eq!(rows(&ids[3]), 3, "the newest keeps every row");
    assert_eq!(rows(&ids[2]), 2, "older ones keep failed and not found rows");
    assert_eq!(rows(&ids[1]), 2);
    // Counts stay as they were: the summary keeps telling the whole story
    assert_eq!(s.job(&ids[2]).unwrap().unwrap().done, 1);

    let later = now_sec() + 31 * 86_400;
    let removed = s.prune(keep, later).unwrap();
    assert_eq!(removed.len(), 3, "everything past the retention days");
}

/// Resume skips the files a job's log lists: an interrupted or stopped job keeps every row when
/// older jobs are trimmed, and a reopened job goes on after its last row
#[test]
fn resumable_jobs_keep_their_rows_and_reopen_after_the_last_one() {
    let dir = TestDir::new("tooljobs_resumable");
    let mut s = store(&dir);
    let rows3 = [
        item(0, ItemState::Done, "/a"),
        item(1, ItemState::Failed, "/b"),
        item(2, ItemState::Skipped, "/c"),
    ];
    let interrupted = s.create_job(ToolKind::Converter, &serde_json::Value::Null).unwrap();
    s.append_items(&interrupted, &rows3).unwrap();
    s.interrupt_job(&interrupted).unwrap();
    let completed = s.create_job(ToolKind::Converter, &serde_json::Value::Null).unwrap();
    s.append_items(&completed, &rows3).unwrap();
    s.finish_job(&completed, false).unwrap();
    let newest = s.create_job(ToolKind::Converter, &serde_json::Value::Null).unwrap();
    s.finish_job(&newest, false).unwrap();

    let keep = Retention {
        days: 30,
        keep_full: 1,
        max_jobs: 10,
    };
    s.prune(keep, now_sec()).unwrap();
    let all = ItemQuery {
        limit: 10,
        ..Default::default()
    };
    assert_eq!(
        page(&s, &interrupted, all.clone()).len(),
        3,
        "kept whole, to be resumed"
    );
    assert_eq!(page(&s, &completed, all).len(), 1, "a completed one keeps its failures");

    assert_eq!(s.reopen_job(&completed).unwrap(), None, "completed jobs don't resume");
    assert_eq!(s.reopen_job(&interrupted).unwrap(), Some((3, 3)));
    assert_eq!(s.job(&interrupted).unwrap().unwrap().status, ToolJobStatus::Running);
    assert_eq!(s.reopen_job(&interrupted).unwrap(), None, "already running");
    let mut paths = vec![];
    s.for_each_path(&interrupted, |p| paths.push(p.to_string())).unwrap();
    assert_eq!(paths, ["/a", "/b", "/c"]);
}

/// A `tools.db` of the first version (no phase columns) opens, gains them and keeps its jobs
#[test]
fn an_older_database_gains_the_phase_columns() {
    let dir = TestDir::new("tooljobs_migrate");
    let db = dir.join("database");
    std::fs::create_dir_all(&db).unwrap();
    {
        let conn = rusqlite::Connection::open(db.join("tools.db")).unwrap();
        conn.execute_batch(
            "CREATE TABLE tool_jobs (job_id TEXT PRIMARY KEY, kind TEXT NOT NULL, status TEXT NOT NULL,
                request TEXT NOT NULL, total INTEGER NOT NULL DEFAULT 0, done INTEGER NOT NULL DEFAULT 0,
                skipped INTEGER NOT NULL DEFAULT 0, failed INTEGER NOT NULL DEFAULT 0,
                missing INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL, finished_at INTEGER);
             INSERT INTO tool_jobs (job_id, kind, status, request, created_at, updated_at)
                VALUES ('old', 'converter', 'completed', 'null', 1, 1);",
        )
        .unwrap();
    }
    let mut s = store(&dir);
    let old = s.job("old").unwrap().unwrap();
    assert_eq!((old.parent_id, old.phase, old.plan), (None, None, vec![]));
    let parent = s.create_job(ToolKind::Standardize, &serde_json::Value::Null).unwrap();
    s.set_plan(&parent, &[ToolKind::Repair, ToolKind::Loudness]).unwrap();
    let child = s
        .create_phase_job(ToolKind::Repair, &serde_json::Value::Null, Some((&parent, 1)))
        .unwrap();
    let listed = s.list_jobs(10).unwrap();
    assert_eq!(listed.len(), 3, "two top-level jobs and the phase");
    let p = listed.iter().find(|j| j.job_id == parent).unwrap();
    assert_eq!(p.plan, [ToolKind::Repair, ToolKind::Loudness]);
    assert_eq!(s.children(&parent).unwrap()[0].job_id, child);
    // Clearing the parent takes its phases
    s.finish_job(&child, false).unwrap();
    s.finish_job(&parent, false).unwrap();
    s.delete_job(&parent).unwrap();
    assert!(s.job(&child).unwrap().is_none());
}

#[test]
fn job_log_writes_in_batches_and_finishes() {
    let dir = TestDir::new("tooljobs_log");
    let jobs = Arc::new(ToolJobs::at(dir.path()));
    let log = JobLog::begin(&jobs, ToolKind::Converter, &serde_json::json!({"x": 1}));
    let id = log.job_id().unwrap().to_string();
    log.set_total(1200);
    for i in 0..1200 {
        let p = PathBuf::from(format!("/m/{i}.flac"));
        let out = PathBuf::from(format!("/m/{i}.mp3"));
        let state = if i % 100 == 0 {
            ItemState::Failed
        } else {
            ItemState::Done
        };
        log.file(&p, state, None, Some(&out));
    }
    log.file(
        Path::new("/m/same.mp3"),
        ItemState::Skipped,
        None,
        Some(Path::new("/m/same.mp3")),
    );
    log.finish(false);
    log.finish(true); // a second finish changes nothing
    let job = jobs.with(|s| s.job(&id)).flatten().unwrap();
    assert_eq!(job.status, ToolJobStatus::CompletedWithErrors);
    assert_eq!((job.total, job.done, job.failed, job.skipped), (1200, 1188, 12, 1));
    let rows = jobs
        .with(|s| {
            s.items_page(
                &id,
                &ItemQuery {
                    after_seq: Some(1199),
                    limit: 10,
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].output, None, "an output equal to the input is not repeated");
    let first = jobs
        .with(|s| {
            s.items_page(
                &id,
                &ItemQuery {
                    limit: 1,
                    ..Default::default()
                },
            )
        })
        .unwrap();
    assert_eq!(first[0].output.as_deref(), Some("/m/0.mp3"));
}

#[test]
fn a_run_that_ends_without_finishing_is_interrupted() {
    let dir = TestDir::new("tooljobs_drop");
    let jobs = Arc::new(ToolJobs::at(dir.path()));
    let log = JobLog::begin(&jobs, ToolKind::Autotag, &());
    let id = log.job_id().unwrap().to_string();
    log.file(Path::new("/m/a.mp3"), ItemState::Done, Some("tagged".into()), None);
    drop(log);
    let job = jobs.with(|s| s.job(&id)).flatten().unwrap();
    assert_eq!(job.status, ToolJobStatus::Interrupted);
    assert_eq!(job.done, 1, "what was buffered is written");
}

#[test]
fn a_disabled_log_records_nothing() {
    let jobs = Arc::new(ToolJobs::disabled());
    let log = JobLog::begin(&jobs, ToolKind::Repair, &());
    assert!(log.job_id().is_none());
    log.file(Path::new("/a"), ItemState::Done, None, None);
    log.finish(false);
}

/// Spec: a job of a whole library. Paging, filtering and searching one million rows stay within a
/// time limit, and a page never holds more than its limit
#[test]
fn a_million_rows_page_filter_and_search_fast() {
    let dir = TestDir::new("tooljobs_million");
    let mut s = store(&dir);
    let id = s.create_job(ToolKind::Analyzer, &serde_json::Value::Null).unwrap();
    const N: i64 = 1_000_000;
    let mut batch = Vec::with_capacity(10_000);
    for seq in 0..N {
        let state = if seq % 1000 == 7 {
            ItemState::Failed
        } else {
            ItemState::Done
        };
        batch.push(item(
            seq,
            state,
            &format!("/Music/Artist {}/Track {seq:07}.flac", seq % 500),
        ));
        if batch.len() == 10_000 {
            s.append_items(&id, &batch).unwrap();
            batch.clear();
        }
    }
    let job = s.job(&id).unwrap().unwrap();
    assert_eq!((job.done, job.failed), (999_000, 1000));

    // Generous in debug builds (coverage), tight in release
    let limit = if cfg!(debug_assertions) { 3000 } else { 300 };
    let timed = |q: ItemQuery| {
        let t = Instant::now();
        let rows = page(&s, &id, q);
        (rows, t.elapsed().as_millis())
    };
    let cases = [
        (
            "first page",
            ItemQuery {
                limit: 200,
                ..Default::default()
            },
            200,
        ),
        (
            "deep page",
            ItemQuery {
                after_seq: Some(900_000),
                limit: 200,
                ..Default::default()
            },
            200,
        ),
        (
            "failures",
            ItemQuery {
                state: Some(ItemState::Failed),
                limit: 200,
                ..Default::default()
            },
            200,
        ),
        (
            "failures, deep",
            ItemQuery {
                state: Some(ItemState::Failed),
                after_seq: Some(990_000),
                limit: 200,
                ..Default::default()
            },
            10,
        ),
        (
            "search",
            ItemQuery {
                search: Some("track 000999".into()),
                limit: 200,
                ..Default::default()
            },
            10,
        ),
    ];
    for (name, q, want) in cases {
        let (rows, ms) = timed(q);
        assert_eq!(rows.len(), want, "{name}");
        assert!(ms < limit, "{name} took {ms} ms (limit {limit})");
    }
    // A limit above the cap is clamped: one page never holds the whole job
    let (rows, _) = timed(ItemQuery {
        limit: 5_000_000,
        ..Default::default()
    });
    assert_eq!(rows.len(), 1000);
}
