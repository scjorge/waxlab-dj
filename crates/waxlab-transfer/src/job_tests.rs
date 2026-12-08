//! Delete jobs and the check made before resuming an interrupted copy (the paths a power loss or
//! a pulled drive leaves behind). Every test works in its own temporary folder.

use crate::db::NewTransferItem;
use crate::fs_utils::part_path_for;
use crate::tests::{paused_job, temp_dir, wait_terminal};
use crate::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

fn put(p: &Path, content: &[u8]) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, content).unwrap();
}

fn engine_at(app_data: &Path) -> std::sync::Arc<TransferEngine> {
    TransferEngine::new(TransferDb::open_at(app_data).unwrap(), None).0
}

fn delete_job(engine: &std::sync::Arc<TransferEngine>, op: TransferOp, sources: Vec<PathBuf>) -> TransferJobSummary {
    engine
        .submit_job(CreateJobRequest {
            op,
            sources,
            dest_dir: None,
            pane_id: None,
            options: TransferJobOptions::default(),
        })
        .unwrap()
}

#[tokio::test]
async fn a_permanent_delete_removes_files_before_their_folders() {
    let root = temp_dir("delete_permanent");
    let music = root.join("music");
    put(&music.join("Album/01.mp3"), b"1");
    put(&music.join("Album/CD2/02.mp3"), b"22");
    fs::create_dir_all(music.join("Album/Empty")).unwrap();
    put(&music.join("single.mp3"), b"333");
    put(&music.join("kept.mp3"), b"not chosen");

    let engine = engine_at(&root.join("app_data"));
    let job = delete_job(
        &engine,
        TransferOp::DeletePermanent,
        vec![music.join("Album"), music.join("single.mp3")],
    );
    let done = wait_terminal(&engine, &job.job_id).await;

    assert_eq!(done.status, JobStatus::Completed, "{done:?}");
    assert_eq!((done.done_files, done.failed_files), (3, 0), "{done:?}");
    assert_eq!(done.done_bytes, 6);
    assert!(!music.join("Album").exists() && !music.join("single.mp3").exists());
    assert_eq!(
        fs::read(music.join("kept.mp3")).unwrap(),
        b"not chosen",
        "only what was chosen goes"
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[tokio::test]
async fn a_file_that_cannot_be_deleted_is_reported_and_the_rest_still_goes() {
    use std::os::unix::fs::PermissionsExt;
    let root = temp_dir("delete_locked");
    let music = root.join("music");
    put(&music.join("Set/free.mp3"), b"free");
    put(&music.join("Set/Locked/held.mp3"), b"held");
    let locked = music.join("Set/Locked");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(locked.join("probe"), b"").is_ok() {
        // Running as root (a container): permissions do not stop it, nothing to test here
        let _ = fs::remove_file(locked.join("probe"));
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
        let _ = fs::remove_dir_all(&root);
        return;
    }

    let engine = engine_at(&root.join("app_data"));
    let job = delete_job(&engine, TransferOp::DeletePermanent, vec![music.join("Set")]);
    let done = wait_terminal(&engine, &job.job_id).await;
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();

    assert_eq!(done.status, JobStatus::CompletedWithErrors, "{done:?}");
    assert!(done.failed_files >= 1, "{done:?}");
    assert!(!music.join("Set/free.mp3").exists());
    assert_eq!(fs::read(locked.join("held.mp3")).unwrap(), b"held");
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn deleting_what_is_already_gone_completes_and_touches_nothing() {
    // To the trash: the source is not there any more, so the system trash is never called
    let root = temp_dir("delete_gone");
    put(&root.join("other.mp3"), b"other");
    let engine = engine_at(&root.join("app_data"));
    let job = delete_job(&engine, TransferOp::Delete, vec![root.join("gone.mp3")]);
    let done = wait_terminal(&engine, &job.job_id).await;
    assert_eq!(done.status, JobStatus::Completed, "{done:?}");
    assert_eq!((done.total_files, done.failed_files), (0, 0));
    assert_eq!(fs::read(root.join("other.mp3")).unwrap(), b"other");
    let _ = fs::remove_dir_all(&root);
}

/// Seconds since the epoch of `p`, and the same date written onto `q`
fn same_date(p: &Path, q: &Path) -> i64 {
    let t = fs::metadata(p).unwrap().modified().unwrap();
    fs::File::options()
        .write(true)
        .open(q)
        .unwrap()
        .set_modified(t)
        .unwrap();
    t.duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}

#[tokio::test]
async fn an_interrupted_copy_checks_every_destination_before_resuming() {
    let root = temp_dir("resume_check");
    let app_data = root.join("app_data");
    let (src, dst) = (root.join("src"), root.join("dst"));
    let files: Vec<(&str, Vec<u8>)> = ["truncated", "unflushed", "finished", "pending"]
        .iter()
        .map(|n| (*n, n.repeat(1000).into_bytes()))
        .collect();
    for (name, data) in &files {
        put(&src.join(format!("{name}.wav")), data);
    }
    fs::create_dir_all(&dst).unwrap();
    // Marked done, but the drive kept only half of it
    put(&dst.join("truncated.wav"), &files[0].1[..500]);
    // Being copied: right size and date, content that never reached the disk
    put(&dst.join("unflushed.wav"), &vec![0u8; files[1].1.len()]);
    // Pending in the database but complete on disk
    put(&dst.join("finished.wav"), &files[2].1);
    let id = "44444444-5555-6666-7777-888888888888";
    // A part file of this job left by the power loss
    put(&part_path_for(&dst.join("pending.wav"), id), b"half");

    {
        let mut db = TransferDb::open_at(&app_data).unwrap();
        let sources: Vec<PathBuf> = files.iter().map(|(n, _)| src.join(format!("{n}.wav"))).collect();
        let refs: Vec<&Path> = sources.iter().map(PathBuf::as_path).collect();
        let mut job = paused_job(id, TransferOp::Copy, &refs, &dst);
        job.status = JobStatus::Interrupted;
        db.insert_job(&job).unwrap();
        let item = |name: &str, status| {
            let (s, d) = (src.join(format!("{name}.wav")), dst.join(format!("{name}.wav")));
            let mtime = if d.exists() { same_date(&s, &d) } else { 0 };
            NewTransferItem {
                src_path: s.to_string_lossy().to_string(),
                dst_path: d.to_string_lossy().to_string(),
                is_dir: false,
                size: fs::metadata(&s).unwrap().len(),
                mtime_sec: mtime,
                status,
            }
        };
        db.replace_items_bulk(
            id,
            &[
                item("truncated", ItemStatus::Done),
                item("unflushed", ItemStatus::Copying),
                item("finished", ItemStatus::Pending),
                item("pending", ItemStatus::Pending),
            ],
        )
        .unwrap();
    }

    let engine = engine_at(&app_data);
    engine.resume_job(id).unwrap();
    let done = wait_terminal(&engine, id).await;
    assert_eq!(done.status, JobStatus::Completed, "{done:?}");
    for (name, data) in &files {
        assert_eq!(&fs::read(dst.join(format!("{name}.wav"))).unwrap(), data, "{name}");
        assert_eq!(
            &fs::read(src.join(format!("{name}.wav"))).unwrap(),
            data,
            "{name}: source kept"
        );
    }
    let mut left: Vec<_> = fs::read_dir(&dst).unwrap().flatten().map(|e| e.file_name()).collect();
    left.sort();
    assert_eq!(left.len(), 4, "no part file left: {left:?}");
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_resume_waits_while_the_destination_drive_is_missing() {
    let root = temp_dir("resume_unplugged");
    let app_data = root.join("app_data");
    let src = root.join("src/a.wav");
    put(&src, b"audio");
    let dst = root.join("unplugged/Music");
    let id = "55555555-6666-7777-8888-999999999999";
    {
        let mut db = TransferDb::open_at(&app_data).unwrap();
        let mut job = paused_job(id, TransferOp::Move, &[&src], &dst);
        job.status = JobStatus::Interrupted;
        db.insert_job(&job).unwrap();
        db.replace_items_bulk(
            id,
            &[NewTransferItem {
                src_path: src.to_string_lossy().to_string(),
                dst_path: dst.join("a.wav").to_string_lossy().to_string(),
                is_dir: false,
                size: 5,
                mtime_sec: 0,
                status: ItemStatus::Pending,
            }],
        )
        .unwrap();
    }
    let engine = engine_at(&app_data);
    engine.resume_job(id).unwrap();
    let done = wait_terminal(&engine, id).await;
    assert_eq!(done.status, JobStatus::Interrupted, "{done:?}");
    assert_eq!(done.missing_volume.as_deref(), Some("Disk"));
    assert_eq!(fs::read(&src).unwrap(), b"audio", "the source of the move stays");
    tokio::time::sleep(Duration::from_millis(50)).await;
    let _ = fs::remove_dir_all(&root);
}

/// A job paused with these items, as the database holds it (`status` per item)
fn paused_with(
    app_data: &Path,
    id: &str,
    op: TransferOp,
    dst: &Path,
    policy: ConflictPolicy,
    items: &[(PathBuf, PathBuf, ItemStatus)],
) {
    let mut db = TransferDb::open_at(app_data).unwrap();
    let sources: Vec<&Path> = items.iter().map(|(s, _, _)| s.as_path()).collect();
    let mut job = paused_job(id, op, &sources, dst);
    job.options.conflict_policy = policy;
    db.insert_job(&job).unwrap();
    let rows: Vec<NewTransferItem> = items
        .iter()
        .map(|(s, d, status)| NewTransferItem {
            src_path: s.to_string_lossy().to_string(),
            dst_path: d.to_string_lossy().to_string(),
            is_dir: false,
            // The source's size; the destination's when the source is gone already
            size: fs::metadata(s)
                .or_else(|_| fs::metadata(d))
                .map(|m| m.len())
                .unwrap_or(0),
            mtime_sec: 0,
            status: *status,
        })
        .collect();
    db.replace_items_bulk(id, &rows).unwrap();
}

#[tokio::test]
async fn a_move_never_deletes_a_source_whose_copy_is_not_complete() {
    // Phase 2 of a move (copied → delete the source) after a pause: each destination is checked
    // again first. One was cut short meanwhile (a drive pulled, another app): its source stays.
    let root = temp_dir("move_phase2");
    let app_data = root.join("app_data");
    let (src, dst) = (root.join("src"), root.join("dst"));
    put(&src.join("good.wav"), b"good audio");
    put(&dst.join("good.wav"), b"good audio");
    put(&src.join("cut.wav"), b"complete audio");
    put(&dst.join("cut.wav"), b"compl");
    put(&dst.join("already.wav"), b"source removed before a crash");
    let id = "66666666-7777-8888-9999-aaaaaaaaaaaa";
    paused_with(
        &app_data,
        id,
        TransferOp::Move,
        &dst,
        ConflictPolicy::Rename,
        &[
            (src.join("good.wav"), dst.join("good.wav"), ItemStatus::Copied),
            (src.join("cut.wav"), dst.join("cut.wav"), ItemStatus::Copied),
            (src.join("already.wav"), dst.join("already.wav"), ItemStatus::Copied),
        ],
    );

    let engine = engine_at(&app_data);
    engine.resume_job(id).unwrap();
    let done = wait_terminal(&engine, id).await;
    assert_eq!(done.status, JobStatus::CompletedWithErrors, "{done:?}");
    assert!(!src.join("good.wav").exists(), "a verified copy lets its source go");
    assert_eq!(
        fs::read(src.join("cut.wav")).unwrap(),
        b"complete audio",
        "the only full copy stays"
    );
    assert_eq!(
        fs::read(dst.join("already.wav")).unwrap(),
        b"source removed before a crash"
    );
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[tokio::test]
async fn a_source_that_cannot_be_removed_keeps_both_copies() {
    use std::os::unix::fs::PermissionsExt;
    let root = temp_dir("move_locked_source");
    let app_data = root.join("app_data");
    let (src, dst) = (root.join("src"), root.join("dst"));
    put(&src.join("a.wav"), b"audio");
    put(&dst.join("a.wav"), b"audio");
    fs::set_permissions(&src, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(src.join("probe"), b"").is_ok() {
        let _ = fs::remove_file(src.join("probe"));
        fs::set_permissions(&src, fs::Permissions::from_mode(0o755)).unwrap();
        let _ = fs::remove_dir_all(&root);
        return; // root: permissions do not stop it
    }
    let id = "77777777-8888-9999-aaaa-bbbbbbbbbbbb";
    paused_with(
        &app_data,
        id,
        TransferOp::Move,
        &dst,
        ConflictPolicy::Rename,
        &[(src.join("a.wav"), dst.join("a.wav"), ItemStatus::Copied)],
    );
    let engine = engine_at(&app_data);
    engine.resume_job(id).unwrap();
    let done = wait_terminal(&engine, id).await;
    fs::set_permissions(&src, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(done.failed_files, 1, "{done:?}");
    assert_eq!(fs::read(src.join("a.wav")).unwrap(), b"audio");
    assert_eq!(fs::read(dst.join("a.wav")).unwrap(), b"audio");
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_file_that_appeared_at_the_destination_is_never_written_over() {
    // Between the scan and the copy (a pause, another app) a file took the destination name:
    // "keep both" and a "skip identical" that finds it different both copy beside it
    let root = temp_dir("copy_time_conflict");
    let app_data = root.join("app_data");
    for (n, policy) in [(1, ConflictPolicy::Rename), (2, ConflictPolicy::SkipIdentical)] {
        let (src, dst) = (root.join(format!("src{n}")), root.join(format!("dst{n}")));
        put(&src.join("a.wav"), b"new audio");
        put(&dst.join("a.wav"), b"someone else's file");
        let id = format!("88888888-9999-aaaa-bbbb-cccccccccc0{n}");
        paused_with(
            &app_data,
            &id,
            TransferOp::Copy,
            &dst,
            policy,
            &[(src.join("a.wav"), dst.join("a.wav"), ItemStatus::Pending)],
        );
        let engine = engine_at(&app_data);
        engine.resume_job(&id).unwrap();
        let done = wait_terminal(&engine, &id).await;
        assert_eq!(done.status, JobStatus::Completed, "{policy:?}: {done:?}");
        assert_eq!(
            fs::read(dst.join("a.wav")).unwrap(),
            b"someone else's file",
            "{policy:?}"
        );
        assert_eq!(fs::read(dst.join("a (copy).wav")).unwrap(), b"new audio", "{policy:?}");
    }
    let _ = fs::remove_dir_all(&root);
}

fn copy_job(
    engine: &std::sync::Arc<TransferEngine>,
    op: TransferOp,
    sources: Vec<PathBuf>,
    dest: &Path,
    policy: ConflictPolicy,
) -> TransferJobSummary {
    engine
        .submit_job(CreateJobRequest {
            op,
            sources,
            dest_dir: Some(dest.to_path_buf()),
            pane_id: None,
            options: TransferJobOptions {
                conflict_policy: policy,
                ..Default::default()
            },
        })
        .unwrap()
}

#[tokio::test]
async fn a_file_copied_into_its_own_folder_never_replaces_itself() {
    let root = temp_dir("copy_into_itself");
    let dir = root.join("music");
    put(&dir.join("a.wav"), b"original");
    let engine = engine_at(&root.join("app_data"));
    for policy in [ConflictPolicy::Overwrite, ConflictPolicy::SkipIdentical] {
        let job = copy_job(&engine, TransferOp::Copy, vec![dir.join("a.wav")], &dir, policy);
        let done = wait_terminal(&engine, &job.job_id).await;
        assert!(done.status.is_terminal(), "{policy:?}: {done:?}");
        assert_eq!(fs::read(dir.join("a.wav")).unwrap(), b"original", "{policy:?}");
    }
    assert_eq!(fs::read(dir.join("a (copy).wav")).unwrap(), b"original");
    // Duplicate: beside itself, whatever the destination given
    let job = copy_job(
        &engine,
        TransferOp::Duplicate,
        vec![dir.join("a.wav")],
        &root,
        ConflictPolicy::Rename,
    );
    wait_terminal(&engine, &job.job_id).await;
    assert!(
        fs::read_dir(&dir).unwrap().count() >= 3,
        "the duplicate is in the file's own folder"
    );
    assert_eq!(fs::read(dir.join("a.wav")).unwrap(), b"original");
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_among_the_sources_is_skipped_not_followed() {
    let root = temp_dir("copy_link_source");
    let (src, dst) = (root.join("src"), root.join("dst"));
    put(&src.join("a.wav"), b"audio");
    std::os::unix::fs::symlink(src.join("a.wav"), src.join("link.wav")).unwrap();
    fs::create_dir_all(&dst).unwrap();
    let engine = engine_at(&root.join("app_data"));
    let job = copy_job(
        &engine,
        TransferOp::Copy,
        vec![src.join("link.wav"), src.join("a.wav")],
        &dst,
        ConflictPolicy::Rename,
    );
    let done = wait_terminal(&engine, &job.job_id).await;
    assert!(done.status.is_terminal(), "{done:?}");
    let names: Vec<_> = fs::read_dir(&dst).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(names, ["a.wav"]);
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_copy_to_a_folder_that_is_not_there_fails_and_writes_nothing() {
    let root = temp_dir("copy_no_dest");
    put(&root.join("src/a.wav"), b"audio");
    let engine = engine_at(&root.join("app_data"));
    let job = copy_job(
        &engine,
        TransferOp::Copy,
        vec![root.join("src/a.wav")],
        &root.join("unplugged"),
        ConflictPolicy::Rename,
    );
    let done = wait_terminal(&engine, &job.job_id).await;
    assert_ne!(done.status, JobStatus::Completed, "{done:?}");
    assert!(
        done.error_message
            .as_deref()
            .is_some_and(|e| e.contains("does not exist")),
        "{done:?}"
    );
    assert!(!root.join("unplugged").exists());
    assert_eq!(fs::read(root.join("src/a.wav")).unwrap(), b"audio");
    let _ = fs::remove_dir_all(&root);
}

fn job(engine: &TransferEngine, id: &str) -> Option<TransferJobSummary> {
    engine.list_jobs().unwrap().into_iter().find(|j| j.job_id == id)
}

#[tokio::test]
async fn a_failed_copy_is_retried_and_then_completes() {
    let root = temp_dir("retry_failed");
    let (src, dst) = (root.join("src"), root.join("dst"));
    let name = "retry-after-bad-copy.wav";
    put(&src.join(name), &[7u8; 4096]);
    put(&src.join("fine.wav"), b"fine");
    fs::create_dir_all(&dst).unwrap();
    crate::fs_utils::fault::corrupt_part_of(name);
    let engine = engine_at(&root.join("app_data"));
    let submitted = engine
        .submit_job(CreateJobRequest {
            op: TransferOp::Copy,
            sources: vec![src.join(name), src.join("fine.wav")],
            dest_dir: Some(dst.clone()),
            pane_id: None,
            options: TransferJobOptions {
                verify_checksum: true,
                ..Default::default()
            },
        })
        .unwrap();
    let done = wait_terminal(&engine, &submitted.job_id).await;
    assert_eq!(
        (done.status, done.failed_files),
        (JobStatus::CompletedWithErrors, 1),
        "{done:?}"
    );
    assert!(!dst.join(name).exists());

    // The cause gone: only the failed file is copied again
    crate::fs_utils::fault::stop_corrupting(name);
    engine.retry_failed(&submitted.job_id).unwrap();
    let done = wait_terminal(&engine, &submitted.job_id).await;
    assert_eq!((done.status, done.failed_files), (JobStatus::Completed, 0), "{done:?}");
    assert_eq!(fs::read(dst.join(name)).unwrap(), [7u8; 4096]);
    assert_eq!(fs::read(dst.join("fine.wav")).unwrap(), b"fine");
    // Nothing failed any more: nothing to retry
    assert!(engine.retry_failed(&submitted.job_id).is_err());
    assert!(engine.retry_failed("no-such-job").is_err());
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn finished_jobs_are_cleared_and_an_interrupted_one_dismissed_with_its_parts() {
    let root = temp_dir("clear_dismiss");
    let app_data = root.join("app_data");
    let (src, dst) = (root.join("src"), root.join("dst"));
    put(&src.join("a.wav"), b"a");
    put(&dst.join("pending.wav.keep"), b"the user's own file");
    let id = "99999999-aaaa-bbbb-cccc-dddddddddddd";
    put(&part_path_for(&dst.join("b.wav"), id), b"half");
    {
        let mut db = TransferDb::open_at(&app_data).unwrap();
        let mut j = paused_job(id, TransferOp::Copy, &[&src.join("b.wav")], &dst);
        j.status = JobStatus::Interrupted;
        db.insert_job(&j).unwrap();
    }
    let engine = engine_at(&app_data);
    let finished = copy_job(
        &engine,
        TransferOp::Copy,
        vec![src.join("a.wav")],
        &dst,
        ConflictPolicy::Rename,
    );
    wait_terminal(&engine, &finished.job_id).await;
    engine.mark_ui_synced(&finished.job_id).unwrap();
    assert!(job(&engine, &finished.job_id).unwrap().ui_synced);

    // Clearing takes the finished job only
    assert_eq!(engine.clear_finished().unwrap(), [finished.job_id.clone()]);
    assert!(job(&engine, &finished.job_id).is_none());
    assert!(job(&engine, id).is_some());

    // Dismissing the interrupted one removes it and its part file, nothing else
    engine.dismiss_job(id).unwrap();
    assert!(job(&engine, id).is_none());
    assert!(!part_path_for(&dst.join("b.wav"), id).exists());
    assert_eq!(fs::read(dst.join("pending.wav.keep")).unwrap(), b"the user's own file");
    assert_eq!(fs::read(dst.join("a.wav")).unwrap(), b"a");
    engine.dismiss_job("no-such-job").unwrap();
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn an_interrupted_job_put_first_is_checked_and_completed() {
    let root = temp_dir("prioritize_interrupted");
    let app_data = root.join("app_data");
    let (src, dst) = (root.join("src"), root.join("dst"));
    put(&src.join("a.wav"), b"audio a");
    fs::create_dir_all(&dst).unwrap();
    put(&dst.join("a.wav"), b"aud"); // cut short by the interruption
    let id = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    {
        let mut db = TransferDb::open_at(&app_data).unwrap();
        let mut j = paused_job(id, TransferOp::Copy, &[&src.join("a.wav")], &dst);
        j.status = JobStatus::Interrupted;
        db.insert_job(&j).unwrap();
        db.replace_items_bulk(
            id,
            &[NewTransferItem {
                src_path: src.join("a.wav").to_string_lossy().to_string(),
                dst_path: dst.join("a.wav").to_string_lossy().to_string(),
                is_dir: false,
                size: 7,
                mtime_sec: 0,
                status: ItemStatus::Done,
            }],
        )
        .unwrap();
    }
    let engine = engine_at(&app_data);
    assert!(engine.prioritize_job("no-such-job").is_err());
    engine.prioritize_job(id).unwrap();
    let done = wait_terminal(&engine, id).await;
    assert_eq!(done.status, JobStatus::Completed, "{done:?}");
    assert_eq!(fs::read(dst.join("a.wav")).unwrap(), b"audio a");
    assert!(engine.prioritize_job(id).is_err(), "a finished job cannot be put first");
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_retried_move_that_succeeds_removes_its_sources() {
    // The failure count of the first run stayed after a retry: the job ended "with errors" and a
    // move never reached the step that deletes its sources, leaving every file twice
    let root = temp_dir("retry_move");
    let (src, dst) = (root.join("src"), root.join("dst"));
    let bad = "retry-move-bad.mp3";
    put(&src.join("Album").join(bad), b"precious audio");
    put(&src.join("Album/fine.mp3"), b"fine audio");
    fs::create_dir_all(dst.join("Album")).unwrap(); // merging file by file: the copy path
    crate::fs_utils::fault::corrupt_part_of(bad);
    let engine = engine_at(&root.join("app_data"));
    let submitted = engine
        .submit_job(CreateJobRequest {
            op: TransferOp::Move,
            sources: vec![src.join("Album")],
            dest_dir: Some(dst.clone()),
            pane_id: None,
            options: TransferJobOptions {
                conflict_policy: ConflictPolicy::SkipIdentical,
                verify_checksum: true,
                sanitize_fat_names: false,
            },
        })
        .unwrap();
    let done = wait_terminal(&engine, &submitted.job_id).await;
    assert_eq!(done.failed_files, 1, "{done:?}");
    assert_eq!(fs::read(src.join("Album").join(bad)).unwrap(), b"precious audio");

    crate::fs_utils::fault::stop_corrupting(bad);
    engine.retry_failed(&submitted.job_id).unwrap();
    let done = wait_terminal(&engine, &submitted.job_id).await;
    assert_eq!((done.status, done.failed_files), (JobStatus::Completed, 0), "{done:?}");
    assert_eq!(fs::read(dst.join("Album").join(bad)).unwrap(), b"precious audio");
    assert_eq!(fs::read(dst.join("Album/fine.mp3")).unwrap(), b"fine audio");
    assert!(!src.join("Album").join(bad).exists(), "moved, not copied");
    assert!(
        !src.join("Album/fine.mp3").exists(),
        "the file copied in the first run is moved too"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A request that cannot be done is refused with an error and changes nothing: no source, no
/// destination, a job that is not there, dismissing a running job, prioritizing a finished one.
/// A job still running when the worker died is the one marked interrupted at the next start.
#[tokio::test]
async fn requests_that_cannot_be_done_are_refused_and_change_nothing() {
    let root = temp_dir("refused_requests");
    let app_data = root.join("app_data");
    let src = root.join("song.mp3");
    put(&src, b"song");
    let engine = engine_at(&app_data);

    let request = |sources: Vec<PathBuf>, dest_dir: Option<PathBuf>| CreateJobRequest {
        op: TransferOp::Copy,
        sources,
        dest_dir,
        pane_id: None,
        options: TransferJobOptions::default(),
    };
    assert!(engine.submit_job(request(Vec::new(), Some(root.clone()))).is_err());
    assert!(engine.submit_job(request(vec![src.clone()], None)).is_err());
    assert!(engine.resume_job("missing").is_err());
    assert!(engine.prioritize_job("missing").is_err());
    assert!(engine.list_jobs().unwrap().is_empty());

    let mut running = paused_job("running", TransferOp::Copy, &[&src], &root);
    running.status = JobStatus::Running;
    let mut finished = paused_job("finished", TransferOp::Copy, &[&src], &root);
    finished.status = JobStatus::Completed;
    {
        let mut db = TransferDb::open_at(&app_data).unwrap();
        db.insert_job(&running).unwrap();
        db.insert_job(&finished).unwrap();
    }
    assert!(engine.dismiss_job("running").is_err());
    assert!(engine.prioritize_job("finished").is_err());
    // Prioritizing a job that is already running leaves it as it is
    engine.prioritize_job("running").unwrap();
    assert_eq!(job(&engine, "running").unwrap().status, JobStatus::Running);
    assert_eq!(job(&engine, "finished").unwrap().status, JobStatus::Completed);

    assert_eq!(engine.mark_stale_interrupted().unwrap(), vec!["running".to_string()]);
    assert_eq!(job(&engine, "running").unwrap().status, JobStatus::Interrupted);
    assert_eq!(fs::read(&src).unwrap(), b"song");
    let _ = fs::remove_dir_all(&root);
}

/// A paused delete goes on where it stopped, whether resumed or put first, and removes only its own
/// sources
#[tokio::test]
async fn a_paused_delete_resumed_or_put_first_removes_its_sources() {
    let root = temp_dir("paused_delete");
    let app_data = root.join("app_data");
    let (a, b, kept) = (root.join("a.mp3"), root.join("b.mp3"), root.join("kept.mp3"));
    for p in [&a, &b, &kept] {
        put(p, b"x");
    }
    {
        let mut db = TransferDb::open_at(&app_data).unwrap();
        db.insert_job(&paused_job("del-a", TransferOp::DeletePermanent, &[&a], &root))
            .unwrap();
        db.insert_job(&paused_job("del-b", TransferOp::DeletePermanent, &[&b], &root))
            .unwrap();
    }
    let engine = engine_at(&app_data);
    engine.resume_job("del-a").unwrap();
    engine.prioritize_job("del-b").unwrap();
    assert_eq!(wait_terminal(&engine, "del-a").await.status, JobStatus::Completed);
    assert_eq!(wait_terminal(&engine, "del-b").await.status, JobStatus::Completed);
    assert!(!a.exists() && !b.exists());
    assert!(kept.exists());
    let _ = fs::remove_dir_all(&root);
}
