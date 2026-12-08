// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
pub mod db;
pub mod engine;
mod fast_move;
pub mod fs_utils;
pub mod ipc;
pub mod types;

use anyhow::Error;
use chrono::Local;
use fern::Dispatch;
use log::LevelFilter;
use std::fs::OpenOptions;
use std::path::Path;
use waxlab_shared::{cleanup_old_files, Settings, LOG_RETENTION_DAYS};

pub use db::TransferDb;
pub use engine::{SyncCallback, TransferEngine};
pub use ipc::{run_worker, TransferBridge};
pub use types::*;

/// Initialize dedicated daily log file for `--transfer-worker` so it never races with the GUI log writer.
pub fn setup_worker_logging() -> Result<(), Error> {
    let log_dir = Settings::get_log_folder()?;
    cleanup_old_files(&log_dir, LOG_RETENTION_DAYS);
    let filename = format!("transfer-worker-{}.log", Local::now().format("%Y-%m-%d"));
    let log_path = log_dir.join(filename);
    let file = OpenOptions::new().create(true).append(true).open(log_path)?;
    let level = if cfg!(debug_assertions) {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };

    Dispatch::new()
        .level(LevelFilter::Warn)
        .level_for("waxlab_transfer", level)
        .level_for("waxlab_ui", level)
        .format(move |out, message, record| {
            out.finish(format_args!(
                "{} [{}] {}: {}",
                Local::now().format("%Y-%m-%d %H:%M:%S"),
                record.level(),
                record.target(),
                message
            ))
        })
        .chain(file)
        .apply()?;
    Ok(())
}

/// Helper for tests or CLI diagnostics: check if a file's contents match a source path.
pub fn verify_files_equal(a: &Path, b: &Path) -> Result<bool, Error> {
    use std::io::Read;
    let mut fa = std::fs::File::open(a)?;
    let mut fb = std::fs::File::open(b)?;
    if fa.metadata()?.len() != fb.metadata()?.len() {
        return Ok(false);
    }
    let mut ba = vec![0u8; 64 * 1024];
    let mut bb = vec![0u8; 64 * 1024];
    loop {
        let na = fa.read(&mut ba)?;
        let nb = fb.read(&mut bb)?;
        if na != nb {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
        if ba[..na] != bb[..nb] {
            return Ok(false);
        }
    }
}

#[cfg(test)]
mod job_tests;
#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::NewTransferItem;
    use crate::fs_utils::{part_path_for, sanitize_fat_component, unique_dest_path_typed};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, UNIX_EPOCH};

    pub(crate) fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join("waxlab_transfer_tests")
            .join(format!("{}_{}", name, uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    use std::path::PathBuf;

    pub(crate) async fn wait_terminal(engine: &TransferEngine, job_id: &str) -> TransferJobSummary {
        for _ in 0..200 {
            let jobs = engine.list_jobs().unwrap();
            if let Some(j) = jobs.into_iter().find(|j| j.job_id == job_id) {
                if j.status.is_terminal() || j.status == JobStatus::Paused || j.status == JobStatus::Interrupted {
                    return j;
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("Timed out waiting for job {job_id}");
    }

    #[test]
    fn test_unique_dest_path_typed_folders_with_dots() {
        let dir = temp_dir("unique_dots");
        fs::create_dir_all(dir.join("2026.05 Techno")).unwrap();
        let next = unique_dest_path_typed(&dir, "2026.05 Techno", true);
        assert_eq!(next.file_name().unwrap().to_str().unwrap(), "2026.05 Techno (copy)");

        fs::write(dir.join("Track.01.mp3"), b"123").unwrap();
        let next_file = unique_dest_path_typed(&dir, "Track.01.mp3", false);
        assert_eq!(next_file.file_name().unwrap().to_str().unwrap(), "Track.01 (copy).mp3");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_sanitize_fat_component() {
        assert_eq!(sanitize_fat_component("Track: 01? *mix*."), "Track_ 01_ _mix_");
        assert_eq!(sanitize_fat_component("..."), "_");
    }

    #[tokio::test]
    async fn test_copy_preserves_mtime_and_verifies_checksum() {
        let root = temp_dir("copy_checksum");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(src_dir.join("Sub.Folder")).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        let src_file = src_dir.join("Sub.Folder").join("set.wav");
        let payload: Vec<u8> = (0..(3 * 1024 * 1024 + 17)).map(|i| (i % 251) as u8).collect();
        fs::write(&src_file, &payload).unwrap();
        let fixed_mtime = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        fs::OpenOptions::new()
            .write(true)
            .open(&src_file)
            .unwrap()
            .set_modified(fixed_mtime)
            .unwrap();

        let synced_count = Arc::new(AtomicUsize::new(0));
        let synced_clone = Arc::clone(&synced_count);
        let sync_cb: SyncCallback = Arc::new(move |batch| {
            synced_clone.fetch_add(batch.pairs.len(), Ordering::SeqCst);
        });

        let db = TransferDb::open_at(&app_data).unwrap();
        let (engine, _rx) = TransferEngine::new(db, Some(sync_cb));
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![src_dir.join("Sub.Folder")],
                dest_dir: Some(dst_dir.clone()),
                pane_id: Some("left".to_string()),
                options: TransferJobOptions {
                    conflict_policy: ConflictPolicy::Rename,
                    verify_checksum: true,
                    sanitize_fat_names: true,
                },
            })
            .unwrap();

        let done = wait_terminal(&engine, &job.job_id).await;
        assert_eq!(done.status, JobStatus::Completed);
        assert_eq!(done.done_files, 1);
        assert_eq!(done.done_bytes, payload.len() as u64);
        assert_eq!(synced_count.load(Ordering::SeqCst), 1);

        let copied_file = dst_dir.join("Sub.Folder").join("set.wav");
        assert!(verify_files_equal(&src_file, &copied_file).unwrap());
        let copied_mtime = fs::metadata(&copied_file)
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        assert_eq!(copied_mtime, 1_700_000_000);

        let _ = fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn test_power_loss_recovery_cleans_parts_and_requeues_truncated() {
        let root = temp_dir("power_loss");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        let f1 = src_dir.join("01_ok.mp3");
        let f2 = src_dir.join("02_truncated.mp3");
        let f3 = src_dir.join("03_pending.mp3");
        fs::write(&f1, vec![1u8; 4096]).unwrap();
        fs::write(&f2, vec![2u8; 8192]).unwrap();
        fs::write(&f3, vec![3u8; 2048]).unwrap();

        // Simulate a job that was mid-flight when power went out:
        // - f1 copied cleanly
        // - f2 marked done in DB, but FAT32 truncated it to 100 bytes on disk!
        // - f3 left copying with a stale .waxlab.<tag>.part file on disk
        let job_id = "11111111-2222-3333-4444-555555555555".to_string();
        let dst1 = dst_dir.join("01_ok.mp3");
        let dst2 = dst_dir.join("02_truncated.mp3");
        let dst3 = dst_dir.join("03_pending.mp3");
        fs::write(&dst1, vec![1u8; 4096]).unwrap();
        fs::write(&dst2, vec![2u8; 100]).unwrap(); // truncated!
        let stale_part = part_path_for(&dst3, &job_id);
        fs::write(&stale_part, vec![9u8; 512]).unwrap();

        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            let now = db::now_ts();
            db.insert_job(&TransferJobSummary {
                job_id: job_id.clone(),
                op: TransferOp::Move,
                status: JobStatus::Running,
                sources: vec![
                    f1.to_string_lossy().to_string(),
                    f2.to_string_lossy().to_string(),
                    f3.to_string_lossy().to_string(),
                ],
                dest_dir: dst_dir.to_string_lossy().to_string(),
                dest_label: "USB".to_string(),
                pane_id: None,
                options: TransferJobOptions::default(),
                total_files: 3,
                done_files: 2,
                skipped_files: 0,
                failed_files: 0,
                total_bytes: 4096 + 8192 + 2048,
                done_bytes: 4096 + 8192,
                speed_bps: 0,
                eta_sec: None,
                current_file: Some("03_pending.mp3".to_string()),
                current_file_bytes: 512,
                current_file_total_bytes: 2048,
                error_message: None,
                warnings: Vec::new(),
                recent_errors: Vec::new(),
                created_at: now,
                updated_at: now,
                started_at: Some(now),
                finished_at: None,
                ui_synced: false,
                can_resume: false,
                missing_volume: None,
            })
            .unwrap();
            db.replace_items_bulk(
                &job_id,
                &[
                    NewTransferItem {
                        src_path: f1.to_string_lossy().to_string(),
                        dst_path: dst1.to_string_lossy().to_string(),
                        is_dir: false,
                        size: 4096,
                        mtime_sec: 0,
                        status: ItemStatus::Copied,
                    },
                    NewTransferItem {
                        src_path: f2.to_string_lossy().to_string(),
                        dst_path: dst2.to_string_lossy().to_string(),
                        is_dir: false,
                        size: 8192,
                        mtime_sec: 0,
                        status: ItemStatus::Copied,
                    },
                    NewTransferItem {
                        src_path: f3.to_string_lossy().to_string(),
                        dst_path: dst3.to_string_lossy().to_string(),
                        is_dir: false,
                        size: 2048,
                        mtime_sec: 0,
                        status: ItemStatus::Copying,
                    },
                ],
            )
            .unwrap();
        }

        // Reboot simulation: open DB, mark stale running -> interrupted, then resume
        let mut db = TransferDb::open_at(&app_data).unwrap();
        let interrupted = db.mark_stale_running_as_interrupted().unwrap();
        assert_eq!(interrupted, vec![job_id.clone()]);
        let job_interrupted = db.get_job(&job_id).unwrap().unwrap();
        assert_eq!(job_interrupted.status, JobStatus::Interrupted);
        assert!(job_interrupted.can_resume);

        let (engine, _rx) = TransferEngine::new(db, None);
        engine.resume_job(&job_id).unwrap();
        let finished = wait_terminal(&engine, &job_id).await;
        assert_eq!(finished.status, JobStatus::Completed);
        assert!(!stale_part.exists());
        assert!(verify_files_equal_bytes(&dst1, &[1u8; 4096]));
        assert!(verify_files_equal_bytes(&dst2, &[2u8; 8192]));
        assert!(verify_files_equal_bytes(&dst3, &[3u8; 2048]));
        // Move Phase 2 deleted sources only after all 3 were verified on destination
        assert!(!f1.exists());
        assert!(!f2.exists());
        assert!(!f3.exists());

        let _ = fs::remove_dir_all(&root);
    }

    /// Power loss after the rename but before the data reached the disk leaves a destination with
    /// the right size and mtime but wrong content. Resume must not trust it. Also a move whose
    /// source was already deleted (DB update lost) must not be reported as a failure.
    #[tokio::test]
    async fn test_power_loss_recovery_rejects_unverified_destination() {
        let root = temp_dir("power_loss_zeros");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        let f_zero = src_dir.join("01_zeroed.mp3");
        let f_gone = src_dir.join("02_source_gone.mp3");
        fs::write(&f_zero, vec![7u8; 6000]).unwrap();
        let mtime = 1_700_000_000i64;
        let set_mtime = |p: &Path| {
            let f = fs::OpenOptions::new().write(true).open(p).unwrap();
            f.set_modified(UNIX_EPOCH + Duration::from_secs(mtime as u64)).unwrap();
        };
        set_mtime(&f_zero);

        let dst_zero = dst_dir.join("01_zeroed.mp3");
        let dst_gone = dst_dir.join("02_source_gone.mp3");
        fs::write(&dst_zero, vec![0u8; 6000]).unwrap(); // right size, wrong bytes
        set_mtime(&dst_zero);
        fs::write(&dst_gone, vec![5u8; 3000]).unwrap(); // copied; source already removed

        let job_id = "22222222-3333-4444-5555-666666666666".to_string();
        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            let now = db::now_ts();
            db.insert_job(&TransferJobSummary {
                job_id: job_id.clone(),
                op: TransferOp::Move,
                status: JobStatus::Running,
                sources: vec![
                    f_zero.to_string_lossy().to_string(),
                    f_gone.to_string_lossy().to_string(),
                ],
                dest_dir: dst_dir.to_string_lossy().to_string(),
                dest_label: "USB".to_string(),
                pane_id: None,
                options: TransferJobOptions::default(),
                total_files: 2,
                done_files: 1,
                skipped_files: 0,
                failed_files: 0,
                total_bytes: 9000,
                done_bytes: 3000,
                speed_bps: 0,
                eta_sec: None,
                current_file: None,
                current_file_bytes: 0,
                current_file_total_bytes: 0,
                error_message: None,
                warnings: Vec::new(),
                recent_errors: Vec::new(),
                created_at: now,
                updated_at: now,
                started_at: Some(now),
                finished_at: None,
                ui_synced: false,
                can_resume: false,
                missing_volume: None,
            })
            .unwrap();
            db.replace_items_bulk(
                &job_id,
                &[
                    NewTransferItem {
                        src_path: f_zero.to_string_lossy().to_string(),
                        dst_path: dst_zero.to_string_lossy().to_string(),
                        is_dir: false,
                        size: 6000,
                        mtime_sec: mtime,
                        status: ItemStatus::Pending,
                    },
                    NewTransferItem {
                        src_path: f_gone.to_string_lossy().to_string(),
                        dst_path: dst_gone.to_string_lossy().to_string(),
                        is_dir: false,
                        size: 3000,
                        mtime_sec: 0,
                        status: ItemStatus::Copied,
                    },
                ],
            )
            .unwrap();
        }

        let mut db = TransferDb::open_at(&app_data).unwrap();
        db.mark_stale_running_as_interrupted().unwrap();
        let (engine, _rx) = TransferEngine::new(db, None);
        engine.resume_job(&job_id).unwrap();
        let finished = wait_terminal(&engine, &job_id).await;
        assert_eq!(finished.status, JobStatus::Completed, "{:?}", finished.error_message);
        assert_eq!(finished.failed_files, 0);
        assert!(
            verify_files_equal_bytes(&dst_zero, &[7u8; 6000]),
            "zeroed destination must be recopied"
        );
        assert!(verify_files_equal_bytes(&dst_gone, &[5u8; 3000]));
        assert!(!f_zero.exists());

        let _ = fs::remove_dir_all(&root);
    }

    fn job_request(op: TransferOp, sources: Vec<PathBuf>, dest: &Path, policy: ConflictPolicy) -> CreateJobRequest {
        CreateJobRequest {
            op,
            sources,
            dest_dir: Some(dest.to_path_buf()),
            pane_id: None,
            options: TransferJobOptions {
                conflict_policy: policy,
                verify_checksum: false,
                sanitize_fat_names: true,
            },
        }
    }

    /// Two items of one job may land on one name (case-only names on a case-insensitive drive,
    /// FAT name sanitizing, sources from two folders). With "overwrite" the second replaced the
    /// first: a same-volume move lost it for good.
    #[tokio::test]
    async fn items_of_one_job_never_overwrite_each_other() {
        for op in [TransferOp::Move, TransferOp::Copy] {
            let root = temp_dir("same_name_items");
            let (a, b, dst) = (root.join("a"), root.join("b"), root.join("dst"));
            for d in [&a, &b, &dst] {
                fs::create_dir_all(d).unwrap();
            }
            fs::write(a.join("song.mp3"), vec![1u8; 4000]).unwrap();
            fs::write(b.join("song.mp3"), vec![2u8; 4000]).unwrap();
            let db = TransferDb::open_at(&root.join("app_data")).unwrap();
            let (engine, _rx) = TransferEngine::new(db, None);
            let req = job_request(
                op,
                vec![a.join("song.mp3"), b.join("song.mp3")],
                &dst,
                ConflictPolicy::Overwrite,
            );
            let job = engine.submit_job(req).unwrap();
            let done = wait_terminal(&engine, &job.job_id).await;
            assert!(done.status.is_terminal(), "{op:?}: {:?}", done.error_message);
            let mut contents: Vec<Vec<u8>> = fs::read_dir(&dst)
                .unwrap()
                .flatten()
                .map(|e| fs::read(e.path()).unwrap())
                .collect();
            contents.sort();
            assert_eq!(
                contents,
                vec![vec![1u8; 4000], vec![2u8; 4000]],
                "{op:?}: both files kept"
            );
            let _ = fs::remove_dir_all(&root);
        }
    }

    /// After a crash during an "overwrite" copy the destination still holds the file that was there
    /// before; cancelling with "remove partial files" must keep it (the restart turns the Copying
    /// item back to Pending, so the cleanup never takes that file for the job's own)
    #[tokio::test]
    async fn cancel_cleanup_keeps_a_destination_the_job_never_replaced() {
        let root = temp_dir("cleanup_keeps_old");
        let (src_dir, dst_dir) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let (src, dst) = (src_dir.join("set.wav"), dst_dir.join("set.wav"));
        fs::write(&src, vec![3u8; 5000]).unwrap();
        fs::write(&dst, vec![9u8; 7000]).unwrap(); // the user's older file
        let app_data = root.join("app_data");
        let job_id = "33333333-4444-5555-6666-777777777777".to_string();
        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            let engine_req = job_request(TransferOp::Copy, vec![src.clone()], &dst_dir, ConflictPolicy::Overwrite);
            let now = db::now_ts();
            db.insert_job(&TransferJobSummary {
                job_id: job_id.clone(),
                op: engine_req.op,
                status: JobStatus::Running,
                sources: vec![src.to_string_lossy().to_string()],
                dest_dir: dst_dir.to_string_lossy().to_string(),
                dest_label: String::new(),
                pane_id: None,
                options: engine_req.options,
                total_files: 1,
                done_files: 0,
                skipped_files: 0,
                failed_files: 0,
                total_bytes: 5000,
                done_bytes: 0,
                speed_bps: 0,
                eta_sec: None,
                current_file: None,
                current_file_bytes: 0,
                current_file_total_bytes: 0,
                error_message: None,
                warnings: Vec::new(),
                recent_errors: Vec::new(),
                created_at: now,
                updated_at: now,
                started_at: Some(now),
                finished_at: None,
                ui_synced: false,
                can_resume: false,
                missing_volume: None,
            })
            .unwrap();
            db.replace_items_bulk(
                &job_id,
                &[NewTransferItem {
                    src_path: src.to_string_lossy().to_string(),
                    dst_path: dst.to_string_lossy().to_string(),
                    is_dir: false,
                    size: 5000,
                    mtime_sec: 0,
                    status: ItemStatus::Copying,
                }],
            )
            .unwrap();
        }
        let mut db = TransferDb::open_at(&app_data).unwrap();
        db.mark_stale_running_as_interrupted().unwrap();
        let (engine, _rx) = TransferEngine::new(db, None);
        engine.cancel_job(&job_id, true).unwrap();
        assert!(
            verify_files_equal_bytes(&dst, &[9u8; 7000]),
            "the older file is still there"
        );
        assert!(src.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// A same-volume move that failed on one item stopped there: the items already moved were never
    /// recorded, so the library kept their old paths, and the rest were not moved at all
    #[tokio::test]
    async fn same_volume_move_reports_what_moved_when_one_item_fails() {
        let root = temp_dir("fast_move_partial");
        let (src, dst) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(dst.join("b.mp3")).unwrap(); // a folder where b.mp3 must go
        for n in ["a.mp3", "b.mp3", "c.mp3"] {
            fs::write(src.join(n), n.as_bytes()).unwrap();
        }
        let synced: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
        let synced_cb = Arc::clone(&synced);
        let cb: SyncCallback = Arc::new(move |b| {
            synced_cb
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .extend(b.pairs.iter().cloned())
        });
        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), Some(cb));
        let sources = ["a.mp3", "b.mp3", "c.mp3"].map(|n| src.join(n)).to_vec();
        let job = engine
            .submit_job(job_request(TransferOp::Move, sources, &dst, ConflictPolicy::Overwrite))
            .unwrap();
        let done = wait_terminal(&engine, &job.job_id).await;
        assert_eq!(done.status, JobStatus::CompletedWithErrors, "{:?}", done.error_message);
        assert_eq!((done.done_files, done.failed_files), (2, 1));
        assert!(dst.join("a.mp3").is_file() && dst.join("c.mp3").is_file());
        assert!(src.join("b.mp3").is_file(), "the failed item stays where it was");
        // The status is saved just before the sync callback runs: wait for it, with a deadline
        for _ in 0..200 {
            if synced.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len() >= 2 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let mut moved: Vec<String> = synced
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|(s, _)| s.clone())
            .collect();
        moved.sort();
        let want: Vec<String> = ["a.mp3", "c.mp3"]
            .map(|n| src.join(n).to_string_lossy().to_string())
            .to_vec();
        assert_eq!(moved, want, "the library hears about every moved item");
        let _ = fs::remove_dir_all(&root);
    }

    /// With no known date, "same size" alone made two different files look identical
    #[test]
    fn files_without_a_date_are_never_identical_by_size_alone() {
        let root = temp_dir("identical_no_date");
        let f = root.join("a.mp3");
        fs::write(&f, vec![1u8; 100]).unwrap();
        assert!(!crate::fs_utils::files_look_identical(&f, 100, 0));
        let _ = fs::remove_dir_all(&root);
    }

    /// Symbolic links inside a copied folder are left out; the job said nothing about it
    #[cfg(unix)]
    #[tokio::test]
    async fn skipped_symbolic_links_are_reported() {
        let root = temp_dir("symlink_warning");
        let (src, dst) = (root.join("Set"), root.join("dst"));
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::write(src.join("a.mp3"), b"a").unwrap();
        std::os::unix::fs::symlink(src.join("a.mp3"), src.join("link.mp3")).unwrap();
        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), None);
        let job = engine
            .submit_job(job_request(
                TransferOp::Copy,
                vec![src.clone()],
                &dst,
                ConflictPolicy::Rename,
            ))
            .unwrap();
        let done = wait_terminal(&engine, &job.job_id).await;
        assert!(dst.join("Set/a.mp3").is_file());
        assert!(
            done.warnings.iter().any(|w| w.contains("1 symbolic link")),
            "{:?}",
            done.warnings
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// A same-volume move with "skip identical" put a folder that already existed at the
    /// destination under "Folder (copy)" instead of merging it, as a move to another drive does
    #[tokio::test]
    async fn skip_identical_merges_an_existing_folder_on_the_same_volume() {
        let root = temp_dir("skip_merge");
        let (src, dst) = (root.join("src/Set"), root.join("dst"));
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(dst.join("Set")).unwrap();
        fs::write(src.join("a.mp3"), b"same").unwrap();
        fs::write(dst.join("Set/a.mp3"), b"same").unwrap();
        fs::write(src.join("b.mp3"), b"new").unwrap();
        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), None);
        let job = engine
            .submit_job(job_request(
                TransferOp::Move,
                vec![src.clone()],
                &dst,
                ConflictPolicy::SkipIdentical,
            ))
            .unwrap();
        let done = wait_terminal(&engine, &job.job_id).await;
        assert!(done.status.is_terminal(), "{:?}", done.error_message);
        assert!(!dst.join("Set (copy)").exists(), "merged, not renamed");
        assert_eq!(fs::read(dst.join("Set/b.mp3")).unwrap(), b"new");
        assert_eq!(fs::read(dst.join("Set/a.mp3")).unwrap(), b"same");
        let _ = fs::remove_dir_all(&root);
    }

    fn verify_files_equal_bytes(path: &Path, expected: &[u8]) -> bool {
        fs::read(path).map(|b| b == expected).unwrap_or(false)
    }

    #[tokio::test]
    async fn test_cancel_with_cleanup_partial() {
        let root = temp_dir("cancel_cleanup");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        let src_file = src_dir.join("track.flac");
        fs::write(&src_file, vec![7u8; 16384]).unwrap();

        let db = TransferDb::open_at(&app_data).unwrap();
        let (engine, _rx) = TransferEngine::new(db, None);
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![src_file.clone()],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions::default(),
            })
            .unwrap();
        let _ = wait_terminal(&engine, &job.job_id).await;
        assert!(dst_dir.join("track.flac").exists());

        // Cancel a paused job with cleanup_partial = true removes copied target
        let src2 = src_dir.join("track2.flac");
        fs::write(&src2, vec![8u8; 4096]).unwrap();
        let job_id2 = "22222222-3333-4444-5555-666666666666".to_string();
        let dst2 = dst_dir.join("track2.flac");
        fs::write(&dst2, vec![8u8; 4096]).unwrap();
        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            let now = db::now_ts();
            db.insert_job(&TransferJobSummary {
                job_id: job_id2.clone(),
                op: TransferOp::Copy,
                status: JobStatus::Paused,
                sources: vec![src2.to_string_lossy().to_string()],
                dest_dir: dst_dir.to_string_lossy().to_string(),
                dest_label: "Disk".to_string(),
                pane_id: None,
                options: TransferJobOptions::default(),
                total_files: 1,
                done_files: 1,
                skipped_files: 0,
                failed_files: 0,
                total_bytes: 4096,
                done_bytes: 4096,
                speed_bps: 0,
                eta_sec: None,
                current_file: None,
                current_file_bytes: 0,
                current_file_total_bytes: 0,
                error_message: None,
                warnings: Vec::new(),
                recent_errors: Vec::new(),
                created_at: now,
                updated_at: now,
                started_at: Some(now),
                finished_at: None,
                ui_synced: false,
                can_resume: true,
                missing_volume: None,
            })
            .unwrap();
            db.replace_items_bulk(
                &job_id2,
                &[NewTransferItem {
                    src_path: src2.to_string_lossy().to_string(),
                    dst_path: dst2.to_string_lossy().to_string(),
                    is_dir: false,
                    size: 4096,
                    mtime_sec: 0,
                    status: ItemStatus::Done,
                }],
            )
            .unwrap();
        }

        let db2 = TransferDb::open_at(&app_data).unwrap();
        let (engine2, _rx2) = TransferEngine::new(db2, None);
        engine2.cancel_job(&job_id2, true).unwrap();
        let cancelled = engine2
            .list_jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.job_id == job_id2)
            .unwrap();
        assert_eq!(cancelled.status, JobStatus::Cancelled);
        assert!(!dst2.exists());
        assert!(src2.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_ipc_worker_end_to_end() {
        let root = temp_dir("ipc_e2e");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        fs::write(src_dir.join("mix.mp3"), vec![42u8; 8192]).unwrap();

        let synced = Arc::new(Mutex::new(Vec::<(String, String)>::new()));
        let synced_cl = Arc::clone(&synced);
        let sync_cb: SyncCallback = Arc::new(move |batch| {
            synced_cl
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .extend(batch.pairs.clone());
        });

        let app_data_worker = app_data.clone();
        let handle = std::thread::spawn(move || {
            run_worker(Some(app_data_worker), Some(sync_cb)).unwrap();
        });

        // Wait until lock is held
        for _ in 0..50 {
            if crate::ipc::transfer_endpoint(&app_data).is_running() {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let bridge = TransferBridge::new_at(app_data.clone(), false);
            let mut rx = bridge.subscribe();
            let job = bridge
                .submit_job(CreateJobRequest {
                    op: TransferOp::Copy,
                    sources: vec![src_dir.join("mix.mp3")],
                    dest_dir: Some(dst_dir.clone()),
                    pane_id: Some("left".to_string()),
                    options: TransferJobOptions::default(),
                })
                .await
                .unwrap();

            let mut completed = false;
            for _ in 0..100 {
                if let Ok(Ok(ev)) = tokio::time::timeout(Duration::from_millis(50), rx.recv()).await {
                    if let WorkerEvent::JobUpdated { job: j } = ev {
                        if j.job_id == job.job_id && j.status == JobStatus::Completed {
                            completed = true;
                            break;
                        }
                    }
                }
                if let Ok(list) = bridge.list_jobs() {
                    if list
                        .iter()
                        .any(|j| j.job_id == job.job_id && j.status == JobStatus::Completed)
                    {
                        completed = true;
                        break;
                    }
                }
            }
            assert!(completed);

            // Through the worker: a finished job cannot be retried or put first, nor a missing one
            // resumed; it can be marked seen and cleared
            bridge.mark_ui_synced(&job.job_id).await.unwrap();
            assert!(bridge.retry_failed(&job.job_id).await.is_err());
            assert!(bridge.prioritize_job(&job.job_id).await.is_err());
            assert!(bridge.resume_job("missing").await.is_err());
            bridge.pause_job("missing").await.unwrap();
            bridge.cancel_job("missing", false).await.unwrap();
            bridge.dismiss_job("missing").await.unwrap();
            bridge.clear_finished().await.unwrap();
            assert!(bridge.list_jobs().unwrap().iter().all(|j| j.job_id != job.job_id));
        });

        assert!(dst_dir.join("mix.mp3").exists());
        assert_eq!(
            synced.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len(),
            1
        );

        // The job reads "completed" a moment before the engine counts it as no longer active, and a
        // shutdown asked in that gap answers "busy": ask again until the worker exits (this test hung
        // CI for hours when it asked only once), and fail instead of waiting forever
        let bridge = rt.block_on(async { TransferBridge::new_at(app_data.clone(), false) });
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !handle.is_finished() && std::time::Instant::now() < deadline {
            bridge.shutdown_worker_if_idle();
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(handle.is_finished(), "the idle worker never shut down");
        handle.join().unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn test_auto_prunes_completed_items_and_enforces_retention() {
        let root = temp_dir("auto_prune");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let src_file = src_dir.join("song.mp3");
        fs::write(&src_file, vec![5u8; 4096]).unwrap();

        let db = TransferDb::open_at(&app_data).unwrap();
        let (engine, _rx) = TransferEngine::new(db, None);
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![src_file],
                dest_dir: Some(dst_dir),
                pane_id: None,
                options: TransferJobOptions::default(),
            })
            .unwrap();
        let done = wait_terminal(&engine, &job.job_id).await;
        assert_eq!(done.status, JobStatus::Completed);

        // Completed job summary remains, but its per-file items are pruned automatically
        let mut db2 = TransferDb::open_at(&app_data).unwrap();
        assert!(db2.get_job(&job.job_id).unwrap().is_some());
        assert_eq!(db2.list_items_for_job(&job.job_id).unwrap().len(), 0);

        // With keep_failed = true, only failed items are retained
        let err_job_id = "err-job-1".to_string();
        let now = db::now_ts();
        db2.insert_job(&TransferJobSummary {
            job_id: err_job_id.clone(),
            op: TransferOp::Copy,
            status: JobStatus::CompletedWithErrors,
            sources: vec![],
            dest_dir: String::new(),
            dest_label: String::new(),
            pane_id: None,
            options: TransferJobOptions::default(),
            total_files: 2,
            done_files: 1,
            skipped_files: 0,
            failed_files: 1,
            total_bytes: 200,
            done_bytes: 100,
            speed_bps: 0,
            eta_sec: None,
            current_file: None,
            current_file_bytes: 0,
            current_file_total_bytes: 0,
            error_message: None,
            warnings: vec![],
            recent_errors: vec![],
            created_at: now,
            updated_at: now,
            started_at: Some(now),
            finished_at: Some(now),
            ui_synced: true,
            can_resume: false,
            missing_volume: None,
        })
        .unwrap();
        db2.replace_items_bulk(
            &err_job_id,
            &[
                NewTransferItem {
                    src_path: "ok.mp3".into(),
                    dst_path: "ok_dst.mp3".into(),
                    is_dir: false,
                    size: 100,
                    mtime_sec: 0,
                    status: ItemStatus::Done,
                },
                NewTransferItem {
                    src_path: "bad.mp3".into(),
                    dst_path: "bad_dst.mp3".into(),
                    is_dir: false,
                    size: 100,
                    mtime_sec: 0,
                    status: ItemStatus::Failed,
                },
            ],
        )
        .unwrap();
        db2.prune_items_for_terminal_job(&err_job_id, true).unwrap();
        let kept_items = db2.list_items_for_job(&err_job_id).unwrap();
        assert_eq!(kept_items.len(), 1);
        assert_eq!(kept_items[0].src_path, "bad.mp3");

        // Retention: old terminal job + excess terminal jobs pruned, while paused & interrupted survive
        let make_dummy = |id: &str, status: JobStatus, ts: i64| TransferJobSummary {
            job_id: id.to_string(),
            op: TransferOp::Copy,
            status,
            sources: vec![],
            dest_dir: String::new(),
            dest_label: String::new(),
            pane_id: None,
            options: TransferJobOptions::default(),
            total_files: 1,
            done_files: 0,
            skipped_files: 0,
            failed_files: 0,
            total_bytes: 100,
            done_bytes: 0,
            speed_bps: 0,
            eta_sec: None,
            current_file: None,
            current_file_bytes: 0,
            current_file_total_bytes: 0,
            error_message: None,
            warnings: vec![],
            recent_errors: vec![],
            created_at: ts,
            updated_at: ts,
            started_at: Some(ts),
            finished_at: if status.is_terminal() { Some(ts) } else { None },
            ui_synced: true,
            can_resume: status.can_resume(),
            missing_volume: None,
        };
        let expired_ts = now - (20 * 86_400);
        db2.insert_job(&make_dummy("expired-1", JobStatus::Completed, expired_ts))
            .unwrap();
        db2.insert_job(&make_dummy("paused-keep", JobStatus::Paused, expired_ts))
            .unwrap();
        db2.insert_job(&make_dummy("interrupted-keep", JobStatus::Interrupted, expired_ts))
            .unwrap();

        let pruned = db2.prune_old_finished_jobs(15, 1).unwrap();
        assert!(pruned.contains(&"expired-1".to_string()));
        assert!(!pruned.contains(&"paused-keep".to_string()));
        assert!(!pruned.contains(&"interrupted-keep".to_string()));
        assert!(db2.get_job("paused-keep").unwrap().is_some());
        assert!(db2.get_job("interrupted-keep").unwrap().is_some());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_inspect_volume_fast_and_writable() {
        let dir = temp_dir("vol_info");
        let info = crate::fs_utils::inspect_volume(&dir);
        assert!(!info.read_only);
        assert!(!info.fs_type.is_empty());
        assert!(!info.volume_key.is_empty());
        assert!(info.free_bytes.unwrap_or(0) > 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn test_prioritize_and_fast_lane_preemption() {
        let root = temp_dir("preempt");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(src_dir.join("big_folder")).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        // Create a folder with multiple files (non-fast-lane because it's a folder)
        for i in 0..20 {
            fs::write(
                src_dir.join("big_folder").join(format!("track_{i:02}.wav")),
                vec![(i + 1) as u8; 512 * 1024],
            )
            .unwrap();
        }
        let small_file = src_dir.join("urgent.mp3");
        fs::write(&small_file, vec![99u8; 4096]).unwrap();

        let db = TransferDb::open_at(&app_data).unwrap();
        let (engine, _rx) = TransferEngine::new(db, None);

        let big_job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![src_dir.join("big_folder")],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions::default(),
            })
            .unwrap();

        // Immediately submit a single small file (fast-lane) to the same volume
        let small_job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![small_file],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions::default(),
            })
            .unwrap();

        let small_done = wait_terminal(&engine, &small_job.job_id).await;
        assert_eq!(small_done.status, JobStatus::Completed);
        assert!(dst_dir.join("urgent.mp3").exists());

        // Big job auto-resumes after preemption and finishes cleanly too
        let big_done = wait_terminal(&engine, &big_job.job_id).await;
        assert_eq!(big_done.status, JobStatus::Completed);
        assert_eq!(big_done.done_files, 20);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_prune_all_terminal_items_reclaims_freelist() {
        let root = temp_dir("reclaim_freelist");
        let app_data = root.join("app_data");
        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            let now = db::now_ts();
            db.insert_job(&TransferJobSummary {
                job_id: "old-cancelled".to_string(),
                op: TransferOp::Copy,
                status: JobStatus::Cancelled,
                sources: vec![],
                dest_dir: String::new(),
                dest_label: String::new(),
                pane_id: None,
                options: TransferJobOptions::default(),
                total_files: 500,
                done_files: 0,
                skipped_files: 0,
                failed_files: 0,
                total_bytes: 0,
                done_bytes: 0,
                speed_bps: 0,
                eta_sec: None,
                current_file: None,
                current_file_bytes: 0,
                current_file_total_bytes: 0,
                error_message: None,
                warnings: vec![],
                recent_errors: vec![],
                created_at: now,
                updated_at: now,
                started_at: None,
                finished_at: Some(now),
                ui_synced: true,
                can_resume: false,
                missing_volume: None,
            })
            .unwrap();
            let bulk: Vec<NewTransferItem> = (0..500)
                .map(|i| NewTransferItem {
                    src_path: format!("/src/track_{i:04}.mp3"),
                    dst_path: format!("/dst/track_{i:04}.mp3"),
                    is_dir: false,
                    size: 1024,
                    mtime_sec: 0,
                    status: ItemStatus::Cancelled,
                })
                .collect();
            db.replace_items_bulk("old-cancelled", &bulk).unwrap();
            let pruned = db.prune_all_terminal_items().unwrap();
            assert_eq!(pruned, 500);
            assert!(!db.has_any_items("old-cancelled").unwrap());
            db.reclaim_space();
        }
        let conn = rusqlite::Connection::open(app_data.join("database").join("transfers.db")).unwrap();
        let freelist: i64 = conn.query_row("PRAGMA freelist_count;", [], |r| r.get(0)).unwrap();
        assert_eq!(freelist, 0);
        let _ = fs::remove_dir_all(&root);
    }

    #[tokio::test]
    async fn test_manual_pause_not_overridden_by_preemption() {
        let root = temp_dir("manual_pause_preempt");
        let app_data = root.join("app_data");
        let src_dir = root.join("src");
        let dst_dir = root.join("dst");
        fs::create_dir_all(src_dir.join("big_folder")).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();

        for i in 0..30 {
            fs::write(
                src_dir.join("big_folder").join(format!("track_{i:02}.wav")),
                vec![(i + 1) as u8; 512 * 1024],
            )
            .unwrap();
        }
        let small_file = src_dir.join("urgent.mp3");
        fs::write(&small_file, vec![77u8; 4096]).unwrap();

        let db = TransferDb::open_at(&app_data).unwrap();
        let (engine, _rx) = TransferEngine::new(db, None);

        let big_job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![src_dir.join("big_folder")],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions::default(),
            })
            .unwrap();

        // Preempt with small fast-lane job, then immediately manually pause big_job
        let small_job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![small_file],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions::default(),
            })
            .unwrap();
        engine.pause_job(&big_job.job_id).unwrap();

        let small_done = wait_terminal(&engine, &small_job.job_id).await;
        assert_eq!(small_done.status, JobStatus::Completed);

        // Give the queue a moment to see if it erroneously auto-resumes big_job
        tokio::time::sleep(Duration::from_millis(150)).await;
        let big_after = engine
            .list_jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.job_id == big_job.job_id)
            .unwrap();
        assert_eq!(big_after.status, JobStatus::Paused);

        let _ = fs::remove_dir_all(&root);
    }

    // ---------- regressions found in refactor phase 1 ----------

    pub(crate) fn paused_job(
        id: &str,
        op: TransferOp,
        sources: &[&std::path::Path],
        dest: &std::path::Path,
    ) -> TransferJobSummary {
        let now = db::now_ts();
        TransferJobSummary {
            job_id: id.to_string(),
            op,
            status: JobStatus::Paused,
            sources: sources.iter().map(|p| p.to_string_lossy().to_string()).collect(),
            dest_dir: dest.to_string_lossy().to_string(),
            dest_label: "Disk".to_string(),
            pane_id: None,
            options: TransferJobOptions::default(),
            total_files: sources.len() as u64,
            done_files: 0,
            skipped_files: 0,
            failed_files: 0,
            total_bytes: 0,
            done_bytes: 0,
            speed_bps: 0,
            eta_sec: None,
            current_file: None,
            current_file_bytes: 0,
            current_file_total_bytes: 0,
            error_message: None,
            warnings: Vec::new(),
            recent_errors: Vec::new(),
            created_at: now,
            updated_at: now,
            started_at: Some(now),
            finished_at: None,
            ui_synced: false,
            can_resume: true,
            missing_volume: None,
        }
    }

    /// R-023: a move whose source was already deleted (item Done) holds the only copy at the
    /// destination: cancelling with cleanup must never delete it.
    #[tokio::test]
    async fn r023_cancel_cleanup_never_deletes_the_only_copy_of_a_moved_file() {
        let root = temp_dir("r023");
        let app_data = root.join("app_data");
        let (src_dir, dst_dir) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let moved_src = src_dir.join("moved.flac"); // already deleted by phase 2
        let moved_dst = dst_dir.join("moved.flac");
        fs::write(&moved_dst, vec![5u8; 4096]).unwrap();
        let copied_src = src_dir.join("copied.flac"); // source still there
        let copied_dst = dst_dir.join("copied.flac");
        fs::write(&copied_src, vec![6u8; 4096]).unwrap();
        fs::write(&copied_dst, vec![6u8; 4096]).unwrap();
        let id = "33333333-4444-5555-6666-777777777777";
        {
            let mut db = TransferDb::open_at(&app_data).unwrap();
            db.insert_job(&paused_job(id, TransferOp::Move, &[&moved_src, &copied_src], &dst_dir))
                .unwrap();
            let item = |src: &PathBuf, dst: &PathBuf, status| NewTransferItem {
                src_path: src.to_string_lossy().to_string(),
                dst_path: dst.to_string_lossy().to_string(),
                is_dir: false,
                size: 4096,
                mtime_sec: 0,
                status,
            };
            db.replace_items_bulk(
                id,
                &[
                    item(&moved_src, &moved_dst, ItemStatus::Done),
                    item(&copied_src, &copied_dst, ItemStatus::Copied),
                ],
            )
            .unwrap();
        }
        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&app_data).unwrap(), None);
        engine.cancel_job(id, true).unwrap();
        assert!(
            verify_files_equal_bytes(&moved_dst, &[5u8; 4096]),
            "only copy of a moved file deleted"
        );
        assert!(
            !copied_dst.exists(),
            "a destination whose source still exists is cleaned"
        );
        assert!(copied_src.exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// R-021: moving a folder on the same drive with Overwrite renamed the whole destination
    /// folder away and deleted it: files only present at the destination were lost. Must merge.
    #[tokio::test]
    async fn r021_same_volume_move_overwrite_merges_folders() {
        let root = temp_dir("r021");
        let (src_dir, dst_dir) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(src_dir.join("Album")).unwrap();
        fs::create_dir_all(dst_dir.join("Album")).unwrap();
        fs::write(src_dir.join("Album/01.mp3"), b"new 01").unwrap();
        fs::write(dst_dir.join("Album/01.mp3"), b"old 01").unwrap();
        fs::write(dst_dir.join("Album/02.mp3"), b"only in destination").unwrap();
        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), None);
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Move,
                sources: vec![src_dir.join("Album")],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions {
                    conflict_policy: ConflictPolicy::Overwrite,
                    ..Default::default()
                },
            })
            .unwrap();
        let _ = wait_terminal(&engine, &job.job_id).await;
        assert_eq!(fs::read(dst_dir.join("Album/02.mp3")).unwrap(), b"only in destination");
        assert_eq!(fs::read(dst_dir.join("Album/01.mp3")).unwrap(), b"new 01");
        let _ = fs::remove_dir_all(&root);
    }

    /// R-022: "skip identical" deleted the source of a move when a destination file merely had the
    /// same size and date, without comparing content.
    #[tokio::test]
    async fn r022_skip_identical_move_compares_content_before_deleting_source() {
        let root = temp_dir("r022");
        let (src_dir, dst_dir) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let src = src_dir.join("track.mp3");
        let dst = dst_dir.join("track.mp3");
        fs::write(&src, b"AAAA precious").unwrap();
        fs::write(&dst, b"BBBB othersng").unwrap(); // same size
        let mtime = fs::metadata(&src).unwrap().modified().unwrap();
        fs::File::options()
            .write(true)
            .open(&dst)
            .unwrap()
            .set_modified(mtime)
            .unwrap();
        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), None);
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Move,
                sources: vec![src.clone()],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions {
                    conflict_policy: ConflictPolicy::SkipIdentical,
                    ..Default::default()
                },
            })
            .unwrap();
        let _ = wait_terminal(&engine, &job.job_id).await;
        let mut found = false;
        for e in fs::read_dir(&dst_dir)
            .unwrap()
            .flatten()
            .chain(fs::read_dir(&src_dir).unwrap().flatten())
        {
            if fs::read(e.path()).map(|b| b == b"AAAA precious").unwrap_or(false) {
                found = true;
            }
        }
        assert!(found, "the moved file's content must exist somewhere");
        assert_eq!(fs::read(&dst).unwrap(), b"BBBB othersng");
        let _ = fs::remove_dir_all(&root);
    }

    /// Every file under `dir` (recursively), to prove no `.part` or half copy is left behind
    fn files_under(dir: &Path) -> Vec<PathBuf> {
        walkdir::WalkDir::new(dir)
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            .collect()
    }

    /// With "verify checksum" on, a copy whose written bytes differ from the source (a bad cable, a
    /// failing drive) fails, and the file it would have replaced is kept as it was.
    #[tokio::test]
    async fn checksum_mismatch_fails_the_copy_and_keeps_the_replaced_file() {
        let root = temp_dir("checksum_bad_copy");
        let (src_dir, dst_dir) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(&src_dir).unwrap();
        fs::create_dir_all(&dst_dir).unwrap();
        let name = "checksum-bad-copy.wav";
        let src = src_dir.join(name);
        let payload: Vec<u8> = (0..(1024 * 1024 + 3)).map(|i| (i % 249) as u8).collect();
        fs::write(&src, &payload).unwrap();
        fs::write(dst_dir.join(name), b"the old version").unwrap();
        crate::fs_utils::fault::corrupt_part_of(name);

        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), None);
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Copy,
                sources: vec![src.clone()],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions {
                    conflict_policy: ConflictPolicy::Overwrite,
                    verify_checksum: true,
                    sanitize_fat_names: true,
                },
            })
            .unwrap();
        let done = wait_terminal(&engine, &job.job_id).await;

        assert_ne!(done.status, JobStatus::Completed);
        assert_eq!(done.failed_files, 1);
        assert_eq!(fs::read(&src).unwrap(), payload, "the source is untouched");
        assert_eq!(
            fs::read(dst_dir.join(name)).unwrap(),
            b"the old version",
            "nothing replaced"
        );
        assert_eq!(files_under(&dst_dir), vec![dst_dir.join(name)], "no .part left behind");
        let _ = fs::remove_dir_all(&root);
    }

    /// With "verify checksum" on, a move that copies (across drives, or merging a folder) never
    /// deletes a source whose copy did not match: the source stays and no copy is left.
    #[tokio::test]
    async fn checksum_mismatch_keeps_the_source_of_a_move() {
        let root = temp_dir("checksum_bad_move");
        let (src_dir, dst_dir) = (root.join("src"), root.join("dst"));
        fs::create_dir_all(src_dir.join("Album")).unwrap();
        // An existing "Album" with "skip identical" makes the move merge file by file through the
        // copy path, as a move to another drive does
        fs::create_dir_all(dst_dir.join("Album")).unwrap();
        let (bad, good) = ("checksum-bad-move.mp3", "checksum-good-move.mp3");
        fs::write(src_dir.join("Album").join(bad), b"precious audio that must survive").unwrap();
        fs::write(src_dir.join("Album").join(good), b"this one copies fine").unwrap();
        crate::fs_utils::fault::corrupt_part_of(bad);

        let (engine, _rx) = TransferEngine::new(TransferDb::open_at(&root.join("app_data")).unwrap(), None);
        let job = engine
            .submit_job(CreateJobRequest {
                op: TransferOp::Move,
                sources: vec![src_dir.join("Album")],
                dest_dir: Some(dst_dir.clone()),
                pane_id: None,
                options: TransferJobOptions {
                    conflict_policy: ConflictPolicy::SkipIdentical,
                    verify_checksum: true,
                    sanitize_fat_names: true,
                },
            })
            .unwrap();
        let done = wait_terminal(&engine, &job.job_id).await;

        assert_ne!(done.status, JobStatus::Completed);
        assert_eq!(done.failed_files, 1);
        assert_eq!(
            fs::read(src_dir.join("Album").join(bad)).unwrap(),
            b"precious audio that must survive",
            "a source whose copy failed the checksum is never deleted"
        );
        assert!(
            !dst_dir.join("Album").join(bad).exists(),
            "no corrupt copy under the final name"
        );
        assert_eq!(
            fs::read(dst_dir.join("Album").join(good)).unwrap(),
            b"this one copies fine"
        );
        assert!(
            files_under(&dst_dir)
                .iter()
                .all(|p| !p.to_string_lossy().ends_with(".part")),
            "no .part left behind"
        );
        let _ = fs::remove_dir_all(&root);
    }
}
