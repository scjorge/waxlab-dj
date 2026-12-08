//! Export & Sync (spec `docs/specs/library-export.md`): M3U folders and Apple Music (a fake driver)
//! synced with playlists as background jobs; only what a destination wrote is ever replaced or
//! removed, failures are reported by cause and retried, a stopped sync resumes.
//!
//! The library database is process-wide: tests take a lock and use a temporary data folder. The
//! trash is a folder of the test (`LocalTrash`), never the user's.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use waxlab_app::export::{self, Deps, DestinationKind, ExportDestination, M3uOptions, PlaylistChoice, Selection};
use waxlab_app::playlists::{self, NewNode};
use waxlab_app::testing::TestApp;
use waxlab_app::tooljobs::{ItemQuery, ToolJobItem, ToolJobs, ToolKind};
use waxlab_export::music::{MusicDriver, MusicError, MusicId};
use waxlab_fs::{FaultFs, FileSystem, Op};
use waxlab_test_support::{LocalTrash, TestDir};

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("export_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn app(d: &TestDir) -> TestApp {
    let mut app = TestApp::new();
    app.ctx.tool_jobs = Arc::new(ToolJobs::at(d.join("app_data")));
    app
}

fn node(kind: &str, name: &str, parent: Option<&str>) -> String {
    let n: NewNode =
        serde_json::from_value(json!({ "parentId": parent, "kind": kind, "name": name, "smartLimit": null })).unwrap();
    let v = playlists::create(n).unwrap();
    v["node"]["nodeId"].as_str().unwrap().to_string()
}

/// Audio-like files (the content is never read) in `<d>/music`
fn tracks(d: &TestDir, names: &[&str]) -> Vec<PathBuf> {
    let dir = d.join("music");
    std::fs::create_dir_all(&dir).unwrap();
    names
        .iter()
        .map(|n| {
            let p = dir.join(n);
            std::fs::write(&p, n.as_bytes()).unwrap();
            p
        })
        .collect()
}

/// A folder "Sets" with "Friday" (a, b) and "Saturday" (c), and "Warmup" (a) outside it
struct Tree {
    sets: String,
    friday: String,
    saturday: String,
    warmup: String,
    files: Vec<PathBuf>,
}

fn tree(d: &TestDir) -> Tree {
    let files = tracks(d, &["a.mp3", "b.mp3", "c.mp3"]);
    let sets = node("folder", "Sets", None);
    let friday = node("playlist", "Friday", Some(&sets));
    let saturday = node("playlist", "Saturday", Some(&sets));
    let warmup = node("playlist", "Warmup", None);
    playlists::add_tracks(&friday, &files[..2]).unwrap();
    playlists::add_tracks(&saturday, &files[2..]).unwrap();
    playlists::add_tracks(&warmup, &files[..1]).unwrap();
    Tree {
        sets,
        friday,
        saturday,
        warmup,
        files,
    }
}

/// These folders and playlists, without the library
fn chosen(nodes: &[&str]) -> Selection {
    Selection {
        library: false,
        playlists: PlaylistChoice::Chosen {
            nodes: nodes.iter().map(|s| s.to_string()).collect(),
        },
    }
}

/// The files in the library database as a scan puts them (BPM by index), the scope on `d`
fn index_library(d: &TestDir, files: &[PathBuf], bpm: impl Fn(usize) -> f32) {
    waxlab_app::similarity::set_library_scope(vec![d.path().to_string_lossy().into_owned()], vec![]);
    let scanned: Vec<_> = files
        .iter()
        .enumerate()
        .map(|(i, p)| waxlab_app::similarity::db::ScannedTrackInput {
            path: p.clone(),
            artist: "A".into(),
            title: format!("T{i}"),
            album: String::new(),
            genre: String::new(),
            year: None,
            bpm: Some(bpm(i)),
            key: None,
            mood: String::new(),
            comments: String::new(),
            rating: 0,
            file_size: 1,
            mtime_sec: 1,
            fast_hash: format!("h{i}"),
        })
        .collect();
    waxlab_app::similarity::db::with_db(|db| Ok(db.insert_library_batch(&scanned))).unwrap();
}

fn m3u_destination(name: &str, folder: &Path, nodes: &[&str]) -> ExportDestination {
    ExportDestination {
        id: String::new(),
        name: name.into(),
        kind: DestinationKind::M3u,
        selection: chosen(nodes),
        m3u: Some(M3uOptions {
            folder: folder.to_path_buf(),
            format: Default::default(),
            paths: Default::default(),
            layout: Default::default(),
            conflict: Default::default(),
        }),
        music: None,
        backup: None,
    }
}

/// Save it and return its id (from the list the save answers)
/// Saved: the window that asked gets the id, every window the new list
fn save(app: &TestApp, dest: ExportDestination, deps: &Deps) -> String {
    let lists = app.events.of("exportDestinations").len();
    let v = export::save_with(&app.ctx, dest, deps);
    assert_eq!(v["action"], "exportSaved", "{v}");
    assert!(app.events.of("exportDestinations").len() > lists);
    v["destId"].as_str().unwrap().to_string()
}

fn view(app: &TestApp, id: &str, deps: &Deps) -> Value {
    let v = export::list_with(&app.ctx, deps);
    v["destinations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["destination"]["id"] == id)
        .unwrap()
        .clone()
}

/// Start a sync and wait for its done event; the summary
async fn sync(app: &TestApp, id: &str, retry: bool, deps: &Deps) -> Value {
    let before = app.events.of("exportDone").len();
    let started = export::sync_with(&app.ctx, id, retry, deps.clone());
    assert!(started.is_none(), "{started:?}");
    done(app, before + 1).await
}

async fn done(app: &TestApp, n: usize) -> Value {
    let deadline = Instant::now() + Duration::from_secs(30);
    while app.events.of("exportDone").len() < n && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // The slot is released just after the event
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.ctx.jobs.is_running(waxlab_app::jobs::JobKind::Export) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    app.events.of("exportDone")[n - 1]["summary"].clone()
}

fn rows(app: &TestApp, job: &str) -> Vec<ToolJobItem> {
    let q = ItemQuery {
        limit: 500,
        ..Default::default()
    };
    app.ctx.tool_jobs.with(|s| s.items_page(job, &q)).unwrap()
}

/// The rows of every phase of the sync job
fn phase_rows(app: &TestApp, parent: &str) -> Vec<ToolJobItem> {
    let children = app.ctx.tool_jobs.with(|s| s.children(parent)).unwrap();
    children.iter().flat_map(|c| rows(app, &c.job_id)).collect()
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

fn local_deps(d: &TestDir) -> (Deps, Arc<LocalTrash>) {
    let trash = Arc::new(LocalTrash::new(d.join("trash")));
    (
        Deps {
            fs: trash.clone(),
            music: None,
        },
        trash,
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3u_writes_the_tree_then_only_what_changed_and_trashes_what_left() {
    let _g = isolated();
    let d = TestDir::new("exp_m3u");
    let app = app(&d);
    let t = tree(&d);
    let out = d.join("lists");
    let (deps, trash) = local_deps(&d);
    let id = save(&app, m3u_destination("M3U main", &out, &[&t.sets, &t.warmup]), &deps);
    assert_eq!(view(&app, &id, &deps)["state"], "never");

    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["created"].as_u64()),
        (Some("completed"), Some(3)),
        "{s}"
    );
    let friday = out.join("Sets").join("Friday.m3u8");
    let text = read(&friday);
    assert!(text.starts_with("#EXTM3U\n#EXTINF:"), "{text}");
    assert!(
        text.contains(&t.files[0].to_string_lossy().to_string())
            && text.contains(&t.files[1].to_string_lossy().to_string())
    );
    assert!(out.join("Warmup.m3u8").exists() && out.join("Sets").join("Saturday.m3u8").exists());
    assert!(out.join(".waxlab-export.json").exists());
    assert_eq!(view(&app, &id, &deps)["state"], "upToDate");
    // The sync is a job with its phase, one row per file
    let job = s["jobId"].as_str().unwrap();
    let parent = app.ctx.tool_jobs.with(|s| s.job(job)).unwrap().unwrap();
    assert_eq!(parent.plan, [ToolKind::ExportPlaylists]);
    // Its counts add up to its total (the card shows "3 of 3", not "3 of 0")
    assert_eq!((parent.total, parent.done), (3, 3));
    assert_eq!(phase_rows(&app, job).len(), 3);

    // A playlist changes: pending, then only its file is written again
    playlists::add_tracks(&t.saturday, &t.files[..1]).unwrap();
    let v = view(&app, &id, &deps);
    assert_eq!(v["state"], "pending");
    assert_eq!(v["changes"][0]["label"], "Sets / Saturday");
    assert_eq!(
        (
            v["changes"][0]["tracksBefore"].as_u64(),
            v["changes"][0]["tracksNow"].as_u64()
        ),
        (Some(1), Some(2))
    );
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["updated"].as_u64(), s["unchanged"].as_u64()),
        (Some(1), Some(2)),
        "{s}"
    );

    // A playlist leaves the selection: its file goes to the (test) trash; one edited by the
    // user is left where it is
    std::fs::write(out.join("Warmup.m3u8"), "#EXTM3U\nmine\n").unwrap();
    let mut changed = m3u_destination("M3U main", &out, &[&t.friday]);
    changed.id = id.clone();
    save(&app, changed, &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["removed"].as_u64(), Some(1), "{s}");
    assert_eq!(trash.trashed(), ["Saturday.m3u8"]);
    assert_eq!(read(&out.join("Warmup.m3u8")), "#EXTM3U\nmine\n");
    assert_eq!(s["result"], "warnings");
    assert_eq!(s["problems"][0]["cause"], "editedByUser");
    // Nothing else in the folder was touched, and the audio never
    assert!(friday.exists() && t.files.iter().all(|f| f.exists()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_not_ours_follows_the_conflict_policy() {
    let _g = isolated();
    let d = TestDir::new("exp_conflict");
    let app = app(&d);
    let t = tree(&d);
    let out = d.join("lists");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("Warmup.m3u8"), "theirs").unwrap();
    let (deps, _) = local_deps(&d);
    let mut dest = m3u_destination("M3U conflict", &out, &[&t.warmup]);
    let id = save(&app, dest.clone(), &deps);

    // Skip (the default): theirs is kept, reported
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(read(&out.join("Warmup.m3u8")), "theirs");
    assert_eq!(s["problems"][0]["cause"], "notOurs", "{s}");
    assert_eq!(view(&app, &id, &deps)["state"], "pending");

    // Keep both: ours gets a free name
    dest.id = id.clone();
    dest.m3u.as_mut().unwrap().conflict = export::ExportConflict::KeepBoth;
    save(&app, dest.clone(), &deps);
    sync(&app, &id, false, &deps).await;
    assert_eq!(read(&out.join("Warmup.m3u8")), "theirs");
    assert!(read(&out.join("Warmup (copy).m3u8")).starts_with("#EXTM3U"));
    // Bug: each sync wrote another copy and trashed the one before. Ours is found again
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["unchanged"].as_u64(), s["created"].as_u64(), s["removed"].as_u64()),
        (Some(1), Some(0), Some(0)),
        "{s}"
    );
    playlists::add_tracks(&t.warmup, &t.files[1..2]).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["updated"].as_u64(), s["created"].as_u64()),
        (Some(1), Some(0)),
        "{s}"
    );
    assert_eq!(
        waxlab_test_support::list_names(&out),
        [".waxlab-export.json", "Warmup (copy).m3u8", "Warmup.m3u8"]
    );
    assert_eq!(read(&out.join("Warmup.m3u8")), "theirs");
    assert_eq!(
        read(&out.join("Warmup (copy).m3u8"))
            .lines()
            .filter(|l| l.ends_with(".mp3"))
            .count(),
        2
    );
    assert!(
        waxlab_test_support::list_names(&d.join("trash")).is_empty(),
        "nothing went to the trash"
    );

    // Replace: written over, atomically
    let other = d.join("lists2");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join("Warmup.m3u8"), "theirs").unwrap();
    let mut replace = m3u_destination("M3U replace", &other, &[&t.warmup]);
    replace.m3u.as_mut().unwrap().conflict = export::ExportConflict::Replace;
    let rid = save(&app, replace, &deps);
    sync(&app, &rid, false, &deps).await;
    assert!(read(&other.join("Warmup.m3u8")).starts_with("#EXTM3U"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_write_failing_midway_leaves_complete_files_and_retry_writes_the_rest() {
    let _g = isolated();
    let d = TestDir::new("exp_full");
    let app = app(&d);
    let t = tree(&d);
    let out = d.join("lists");
    // The second playlist file can't be created (disk full); writes alternate with the manifest
    let fs: Arc<dyn FileSystem> = Arc::new(FaultFs::new(LocalTrash::new(d.join("trash"))).fail_on(
        Op::WriteNew,
        3,
        std::io::ErrorKind::StorageFull,
    ));
    let deps = Deps { fs, music: None };
    let id = save(&app, m3u_destination("M3U full", &out, &[&t.sets, &t.warmup]), &deps);

    let s = sync(&app, &id, false, &deps).await;
    assert_eq!((s["created"].as_u64(), s["failed"].as_u64()), (Some(2), Some(1)), "{s}");
    assert_eq!(s["problems"][0]["cause"], "writeFailed");
    assert_eq!(s["failedKeys"].as_array().unwrap().len(), 1);
    // No half-written file under a final name, no leftover temp
    let names = waxlab_test_support::list_names(&out.join("Sets"));
    assert!(names.iter().all(|n| n.ends_with(".m3u8")), "{names:?}");
    for f in names {
        assert!(read(&out.join("Sets").join(f)).starts_with("#EXTM3U"));
    }

    // Retry takes only the failed playlist
    let (ok, _) = local_deps(&d);
    let s = sync(&app, &id, true, &ok).await;
    assert_eq!(
        (s["retry"].as_bool(), s["created"].as_u64(), s["failed"].as_u64()),
        (Some(true), Some(1), Some(0)),
        "{s}"
    );
    assert!(out.join("Sets").join("Friday.m3u8").exists() && out.join("Sets").join("Saturday.m3u8").exists());
    assert_eq!(view(&app, &id, &ok)["state"], "upToDate");
    // Nothing failed now: nothing to retry
    let refused = export::sync_with(&app.ctx, &id, true, ok.clone()).unwrap();
    assert_eq!(refused["reason"], "nothingToRetry");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn destinations_are_checked_when_saved_and_when_started() {
    let _g = isolated();
    let d = TestDir::new("exp_checks");
    let app = app(&d);
    let t = tree(&d);
    let (deps, _) = local_deps(&d);
    let out = d.join("lists");
    save(&app, m3u_destination("M3U one", &out, &[&t.warmup]), &deps);
    // The same folder, or one inside it, is refused
    for folder in [out.clone(), out.join("inner")] {
        let v = export::save_with(&app.ctx, m3u_destination("M3U two", &folder, &[&t.warmup]), &deps);
        assert_eq!(v["reason"], "sameFolder", "{v}");
    }
    let v = export::save_with(&app.ctx, m3u_destination("  ", &d.join("x"), &[]), &deps);
    assert_eq!(v["reason"], "noName");
    // Apple Music without a driver (not macOS)
    let mut music = m3u_destination("Music", &d.join("y"), &[]);
    music.kind = DestinationKind::AppleMusic;
    assert_eq!(export::save_with(&app.ctx, music, &deps)["reason"], "notSupported");

    // A folder on a drive that is gone: unavailable, no job
    let gone = d.join("unplugged").join("drive").join("lists");
    let id = save(&app, m3u_destination("M3U gone", &gone, &[&t.warmup]), &deps);
    assert_eq!(view(&app, &id, &deps)["state"], "unavailable");
    assert_eq!(
        export::sync_with(&app.ctx, &id, false, deps.clone()).unwrap()["reason"],
        "unavailable"
    );
    // A deleted chosen playlist is reported, the rest still syncs
    let id = save(
        &app,
        m3u_destination("M3U deleted", &d.join("lists3"), &[&t.warmup, "gone-id"]),
        &deps,
    );
    assert_eq!(view(&app, &id, &deps)["missingChoices"], json!(["gone-id"]));
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["created"].as_u64(), s["problems"][0]["cause"].as_str()),
        (Some(1), Some("choiceGone"))
    );
    // Deleting a destination leaves its files
    export::delete(&app.ctx, &id);
    assert!(d.join("lists3").join("Warmup.m3u8").exists());
}

// ---------------------------------------------------------------------------------------------
// Apple Music (a fake driver)
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Pl {
    name: String,
    parent: Option<String>,
    folder: bool,
    tracks: Vec<String>,
}

#[derive(Default)]
struct FakeState {
    /// Track id → path
    tracks: HashMap<String, String>,
    playlists: HashMap<String, Pl>,
    next: usize,
    deny: bool,
    timeouts: usize,
    /// After this many more calls, every call times out
    hang_after: Option<usize>,
    /// The next this many `clear` or `append` calls fail (a non-fatal error on one playlist)
    fail_write: usize,
    /// `refresh` fails (Music refused)
    fail_refresh: bool,
    /// The next this many `tracks_exist` calls fail (not fatal)
    fail_exist: usize,
    /// Files `add_files` refuses (by name), as Music with a file it cannot read
    refuse: Vec<String>,
    refreshed: Vec<String>,
}

#[derive(Default)]
struct FakeMusic {
    state: Mutex<FakeState>,
    /// Each add call waits this long (to stop a sync midway)
    delay_ms: u64,
    adds: AtomicUsize,
    /// Each playlist call waits this long (to stop a sync in its playlists phase)
    playlist_delay_ms: u64,
    playlists_set: AtomicUsize,
    /// Tracks sent to `append`, and `tracks_exist` and `count` calls (what a sync costs)
    appended: AtomicUsize,
    exist_calls: AtomicUsize,
    counts: AtomicUsize,
}

impl FakeMusic {
    fn new_id(s: &mut FakeState, prefix: &str) -> String {
        s.next += 1;
        format!("{prefix}{}", s.next)
    }

    fn gate(&self) -> Result<std::sync::MutexGuard<'_, FakeState>, MusicError> {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if s.deny {
            return Err(MusicError::PermissionDenied);
        }
        if let Some(n) = s.hang_after {
            if n == 0 {
                return Err(MusicError::Timeout);
            }
            s.hang_after = Some(n - 1);
        }
        if s.timeouts > 0 {
            s.timeouts -= 1;
            return Err(MusicError::Timeout);
        }
        Ok(s)
    }

    /// Names under the playlist `parent` (None: top level)
    fn children(&self, parent: Option<&str>) -> Vec<String> {
        let s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let mut v: Vec<String> = s
            .playlists
            .values()
            .filter(|p| p.parent.as_deref() == parent)
            .map(|p| p.name.clone())
            .collect();
        v.sort();
        v
    }

    fn by_name(&self, name: &str) -> (String, Pl) {
        let s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        s.playlists
            .iter()
            .find(|(_, p)| p.name == name)
            .map(|(i, p)| (i.clone(), p.clone()))
            .unwrap()
    }

    fn paths_of(&self, name: &str) -> Vec<String> {
        let (_, pl) = self.by_name(name);
        let s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        pl.tracks
            .iter()
            .map(|t| {
                Path::new(&s.tracks[t])
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }
}

impl MusicDriver for FakeMusic {
    fn installed(&self) -> bool {
        true
    }
    fn check(&self) -> Result<(), MusicError> {
        self.gate().map(|_| ())
    }
    fn add_files(&self, paths: &[String]) -> Result<Vec<Option<MusicId>>, MusicError> {
        std::thread::sleep(Duration::from_millis(self.delay_ms));
        self.adds.fetch_add(1, Ordering::SeqCst);
        let mut s = self.gate()?;
        Ok(paths
            .iter()
            .map(|p| {
                if let Some((id, _)) = s.tracks.iter().find(|(_, tp)| *tp == p) {
                    return Some(id.clone());
                }
                // As Music: no FLAC, and a file it cannot read ("bad…") is not added either
                let name = Path::new(p).file_name().unwrap_or_default().to_string_lossy();
                if p.ends_with(".flac") || name.starts_with("bad") || s.refuse.iter().any(|r| *r == name) {
                    return None;
                }
                let id = Self::new_id(&mut s, "T");
                s.tracks.insert(id.clone(), p.clone());
                Some(id)
            })
            .collect())
    }
    fn tracks_exist(&self, ids: &[MusicId]) -> Result<Vec<bool>, MusicError> {
        self.exist_calls.fetch_add(1, Ordering::SeqCst);
        let mut s = self.gate()?;
        if s.fail_exist > 0 {
            s.fail_exist -= 1;
            return Err(MusicError::Failed("Music refused".into()));
        }
        Ok(ids.iter().map(|i| s.tracks.contains_key(i)).collect())
    }
    fn ensure_folder(&self, id: Option<&str>, name: &str, parent: Option<&str>) -> Result<MusicId, MusicError> {
        let mut s = self.gate()?;
        if let Some(pl) = id.and_then(|i| s.playlists.get_mut(i)) {
            pl.name = name.into();
            pl.parent = parent.map(Into::into);
            return Ok(id.unwrap().to_string());
        }
        let new = Self::new_id(&mut s, "F");
        s.playlists.insert(
            new.clone(),
            Pl {
                name: name.into(),
                parent: parent.map(Into::into),
                folder: true,
                tracks: vec![],
            },
        );
        Ok(new)
    }
    fn ensure_playlist(&self, id: Option<&str>, name: &str, parent: &str) -> Result<MusicId, MusicError> {
        self.playlists_set.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(self.playlist_delay_ms));
        let mut s = self.gate()?;
        if let Some(pl) = id.and_then(|i| s.playlists.get_mut(i)) {
            pl.name = name.into();
            pl.parent = Some(parent.into());
            return Ok(id.unwrap().to_string());
        }
        let new = Self::new_id(&mut s, "P");
        s.playlists.insert(
            new.clone(),
            Pl {
                name: name.into(),
                parent: Some(parent.into()),
                folder: false,
                tracks: vec![],
            },
        );
        Ok(new)
    }
    fn clear(&self, playlist: &str) -> Result<(), MusicError> {
        let mut s = self.gate()?;
        if s.fail_write > 0 {
            s.fail_write -= 1;
            return Err(MusicError::Failed("Music refused".into()));
        }
        s.playlists
            .get_mut(playlist)
            .ok_or(MusicError::NotFound)?
            .tracks
            .clear();
        Ok(())
    }
    fn append(&self, playlist: &str, tracks: &[MusicId]) -> Result<(), MusicError> {
        self.appended.fetch_add(tracks.len(), Ordering::SeqCst);
        let mut s = self.gate()?;
        if s.fail_write > 0 {
            s.fail_write -= 1;
            return Err(MusicError::Failed("Music refused".into()));
        }
        // Like the AppleScript adapter, a track no longer in Music is skipped
        let known: Vec<String> = tracks.iter().filter(|t| s.tracks.contains_key(*t)).cloned().collect();
        s.playlists
            .get_mut(playlist)
            .ok_or(MusicError::NotFound)?
            .tracks
            .extend(known);
        Ok(())
    }
    fn count(&self, playlist: &str) -> Result<usize, MusicError> {
        self.counts.fetch_add(1, Ordering::SeqCst);
        let s = self.gate()?;
        Ok(s.playlists.get(playlist).ok_or(MusicError::NotFound)?.tracks.len())
    }
    fn delete_playlist(&self, id: &str) -> Result<(), MusicError> {
        let mut s = self.gate()?;
        assert!(!s.playlists.get(id).is_some_and(|p| p.folder), "a folder was deleted");
        s.playlists.remove(id);
        Ok(())
    }
    fn refresh(&self, ids: &[MusicId]) -> Result<(), MusicError> {
        let mut s = self.gate()?;
        if s.fail_refresh {
            return Err(MusicError::Failed("Music refused".into()));
        }
        s.refreshed.extend(ids.iter().cloned());
        Ok(())
    }
}

fn music_destination(name: &str, nodes: &[&str]) -> ExportDestination {
    ExportDestination {
        id: String::new(),
        name: name.into(),
        kind: DestinationKind::AppleMusic,
        selection: chosen(nodes),
        m3u: None,
        music: Some(export::AppleMusicOptions {
            folder_name: "WaxLab DJ".into(),
            library_playlist: true,
            refresh: true,
        }),
        backup: None,
    }
}

fn music_deps(d: &TestDir, fake: &Arc<FakeMusic>) -> Deps {
    let (mut deps, _) = local_deps(d);
    deps.music = Some(fake.clone());
    deps
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn music_mirrors_the_tree_in_its_folder_and_touches_nothing_else() {
    let _g = isolated();
    let d = TestDir::new("exp_music");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    // The user's own playlist, and a track already in Music
    {
        let mut s = fake.state.lock().unwrap_or_else(PoisonError::into_inner);
        s.playlists.insert(
            "U1".into(),
            Pl {
                name: "Mine".into(),
                parent: None,
                folder: false,
                tracks: vec![],
            },
        );
        s.tracks.insert("T0".into(), t.files[0].to_string_lossy().into_owned());
    }
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music", &[&t.sets, &t.warmup]), &deps);

    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    // a was already in Music: found, not added again
    assert_eq!(
        fake.state.lock().unwrap_or_else(PoisonError::into_inner).tracks.len(),
        3
    );
    assert_eq!(fake.children(None), ["Mine", "WaxLab DJ"]);
    let (root, _) = fake.by_name("WaxLab DJ");
    assert_eq!(fake.children(Some(&root)), ["Sets", "Warmup"]);
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3"]);
    let job = s["jobId"].as_str().unwrap();
    let plan = app.ctx.tool_jobs.with(|s| s.job(job)).unwrap().unwrap().plan;
    assert_eq!(plan, [ToolKind::ExportTracks, ToolKind::ExportPlaylists]);

    // A re-sync: a changed playlist is set again in order, a deleted one in Music comes back,
    // one no longer selected goes; the user's playlist and every track stay
    playlists::add_tracks(&t.friday, &t.files[2..]).unwrap();
    let (saturday, _) = fake.by_name("Saturday");
    fake.state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .playlists
        .remove(&saturday);
    let mut changed = music_destination("Apple Music", &[&t.sets]);
    changed.id = id.clone();
    save(&app, changed, &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["updated"].as_u64(), s["created"].as_u64(), s["removed"].as_u64()),
        (Some(1), Some(1), Some(1)),
        "{s}"
    );
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3", "c.mp3"]);
    assert_eq!(fake.paths_of("Saturday"), ["c.mp3"]);
    assert_eq!(fake.children(Some(&root)), ["Sets"]);
    assert_eq!(fake.children(None), ["Mine", "WaxLab DJ"]);
    assert_eq!(
        fake.state.lock().unwrap_or_else(PoisonError::into_inner).tracks.len(),
        3
    );

    // A file changed since: Music reads its tags again
    std::thread::sleep(Duration::from_millis(1100));
    std::fs::write(&t.files[1], b"new tags").unwrap();
    let mtime = std::time::SystemTime::now() + Duration::from_secs(5);
    std::fs::File::options()
        .write(true)
        .open(&t.files[1])
        .unwrap()
        .set_modified(mtime)
        .unwrap();
    sync(&app, &id, false, &deps).await;
    assert_eq!(
        fake.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .refreshed
            .len(),
        1
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn music_permission_denied_or_hanging_ends_the_sync_with_its_cause() {
    let _g = isolated();
    let d = TestDir::new("exp_music_fail");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).deny = true;
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music denied", &[&t.warmup]), &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["problems"][0]["cause"].as_str()),
        (Some("failed"), Some("musicPermission")),
        "{s}"
    );
    assert_eq!(view(&app, &id, &deps)["state"], "failed");
    assert!(fake
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .playlists
        .is_empty());

    // Music doesn't answer the first check: nothing is tried
    {
        let mut s = fake.state.lock().unwrap_or_else(PoisonError::into_inner);
        s.deny = false;
        s.timeouts = 1;
    }
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["problems"][0]["cause"].as_str()),
        (Some("failed"), Some("musicTimeout")),
        "{s}"
    );
    assert!(fake
        .state
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .playlists
        .is_empty());
    // It answers, then hangs midway three times in a row: the sync gives up
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).hang_after = Some(2);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["problems"][0]["cause"].as_str()),
        (Some("failed"), Some("musicTimeout")),
        "{s}"
    );
    // Back to normal: the sync completes
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).hang_after = None;
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    assert_eq!(fake.paths_of("Warmup"), ["a.mp3"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stopped_music_sync_resumes_without_adding_twice() {
    let _g = isolated();
    let d = TestDir::new("exp_music_stop");
    let app = app(&d);
    let names: Vec<String> = (0..250).map(|i| format!("t{i:03}.mp3")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let files = tracks(&d, &refs);
    let big = node("playlist", "Big", None);
    playlists::add_tracks(&big, &files).unwrap();
    let fake = Arc::new(FakeMusic {
        delay_ms: 300,
        ..Default::default()
    });
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music big", &[&big]), &deps);

    let before = app.events.of("exportDone").len();
    assert!(export::sync_with(&app.ctx, &id, false, deps.clone()).is_none());
    // Stop once the first batch went in
    let deadline = Instant::now() + Duration::from_secs(10);
    while fake.adds.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    export::stop(&app.ctx);
    let s = done(&app, before + 1).await;
    assert_eq!(s["result"], "stopped", "{s}");
    assert_eq!(view(&app, &id, &deps)["state"], "stopped");
    let added = fake.state.lock().unwrap_or_else(PoisonError::into_inner).tracks.len();
    assert!(added > 0 && added < 250, "{added}");

    // Resume: the same job goes on, every file added once, then the playlist
    let job = s["jobId"].as_str().unwrap().to_string();
    let req = app.ctx.tool_jobs.with(|s| s.request(&job)).unwrap().unwrap();
    let before = app.events.of("exportDone").len();
    assert!(export::resume_with(&app.ctx, &job, serde_json::from_value(req).unwrap(), deps.clone()).is_none());
    let s = done(&app, before + 1).await;
    assert_eq!(s["result"], "completed", "{s}");
    assert_eq!(
        fake.state.lock().unwrap_or_else(PoisonError::into_inner).tracks.len(),
        250
    );
    assert_eq!(fake.paths_of("Big").len(), 250);
    let children = app.ctx.tool_jobs.with(|s| s.children(&job)).unwrap();
    assert_eq!(children.len(), 2, "the stopped phase resumed in place");
}

/// Every folder playlist of this name in the fake (a duplicate folder shows as two)
fn folders_named(fake: &FakeMusic, name: &str) -> usize {
    let s = fake.state.lock().unwrap_or_else(PoisonError::into_inner);
    s.playlists.values().filter(|p| p.folder && p.name == name).count()
}

// Bug: a resumed sync skipped the playlists set before the stop, took them for unselected and
// deleted them from Music (and forgot their folders, made again as duplicates next time)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_music_sync_stopped_in_its_playlists_resumes_without_deleting_any() {
    let _g = isolated();
    let d = TestDir::new("exp_music_stop_pl");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic {
        playlist_delay_ms: 300,
        ..Default::default()
    });
    let deps = music_deps(&d, &fake);
    let id = save(
        &app,
        music_destination("Apple Music stop", &[&t.sets, &t.warmup]),
        &deps,
    );

    let before = app.events.of("exportDone").len();
    assert!(export::sync_with(&app.ctx, &id, false, deps.clone()).is_none());
    // Stop once the first playlist (Friday, in Sets) is set
    let deadline = Instant::now() + Duration::from_secs(10);
    while fake.playlists_set.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    export::stop(&app.ctx);
    let s = done(&app, before + 1).await;
    assert_eq!(s["result"], "stopped", "{s}");
    let friday = fake.by_name("Friday").0;

    let job = s["jobId"].as_str().unwrap().to_string();
    let req = app.ctx.tool_jobs.with(|s| s.request(&job)).unwrap().unwrap();
    let before = app.events.of("exportDone").len();
    assert!(export::resume_with(&app.ctx, &job, serde_json::from_value(req).unwrap(), deps.clone()).is_none());
    let s = done(&app, before + 1).await;
    assert_eq!(
        (s["result"].as_str(), s["removed"].as_u64()),
        (Some("completed"), Some(0)),
        "{s}"
    );
    assert_eq!(
        fake.by_name("Friday").0,
        friday,
        "the playlist set before the stop is still there"
    );
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3"]);
    let (root, _) = fake.by_name("WaxLab DJ");
    assert_eq!(fake.children(Some(&root)), ["Sets", "Warmup"]);

    // The next sync finds every playlist and folder: nothing made twice, nothing removed
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["unchanged"].as_u64(), s["removed"].as_u64()),
        (Some("completed"), Some(3), Some(0)),
        "{s}"
    );
    assert_eq!(folders_named(&fake, "Sets"), 1);
    assert_eq!(folders_named(&fake, "WaxLab DJ"), 1);
}

// Bug: a playlist Music refused to update was left out of the kept items and deleted
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_music_playlist_that_fails_to_update_is_kept() {
    let _g = isolated();
    let d = TestDir::new("exp_music_fail_pl");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music refused", &[&t.sets]), &deps);
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    let friday = fake.by_name("Friday").0;

    playlists::add_tracks(&t.friday, &t.files[2..]).unwrap();
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).fail_write = 1;
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (
            s["failed"].as_u64(),
            s["removed"].as_u64(),
            s["failedKeys"].as_array().map(Vec::len)
        ),
        (Some(1), Some(0), Some(1)),
        "{s}"
    );
    assert_eq!(fake.by_name("Friday").0, friday, "still in Music, as it was");
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3"]);

    // Its retry updates the same playlist
    let s = sync(&app, &id, true, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["updated"].as_u64()),
        (Some("completed"), Some(1)),
        "{s}"
    );
    assert_eq!(fake.by_name("Friday").0, friday);
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3", "c.mp3"]);
    assert_eq!(folders_named(&fake, "Sets"), 1);
}

// Bug: a refresh Music refused still recorded the file as read, so it was never asked again
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_refresh_music_refused_is_asked_again_next_time() {
    let _g = isolated();
    let d = TestDir::new("exp_music_refresh");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music refresh", &[&t.warmup]), &deps);
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");

    let later = std::time::SystemTime::now() + Duration::from_secs(5);
    std::fs::File::options()
        .write(true)
        .open(&t.files[0])
        .unwrap()
        .set_modified(later)
        .unwrap();
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).fail_refresh = true;
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["problems"][0]["cause"].as_str()),
        (Some("warnings"), Some("musicFailed")),
        "{s}"
    );
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).fail_refresh = false;
    sync(&app, &id, false, &deps).await;
    assert_eq!(
        fake.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .refreshed
            .len(),
        1,
        "asked again once Music answers"
    );
}

// Bug: the log of a file Music did not add said only "Music did not add this file", in English:
// each row now says why (a format Music never takes, or a file it would not read), as data the
// interface words in the user's language
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_music_did_not_add_is_logged_with_its_reason() {
    let _g = isolated();
    let d = TestDir::new("exp_music_refused");
    let app = app(&d);
    let files = tracks(&d, &["ok.mp3", "lossless.flac", "bad.mp3"]);
    let list = node("playlist", "Mixed", None);
    playlists::add_tracks(&list, &files).unwrap();
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music mixed", &[&list]), &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "warnings", "{s}");

    let notes: HashMap<String, Value> = phase_rows(&app, s["jobId"].as_str().unwrap())
        .into_iter()
        .map(|r| {
            let name = Path::new(&r.path).file_name().unwrap().to_string_lossy().into_owned();
            (
                name,
                serde_json::from_str(r.message.as_deref().unwrap_or("null")).unwrap(),
            )
        })
        .collect();
    assert_eq!(notes["ok.mp3"], json!({ "note": "addedToMusic" }));
    assert_eq!(
        notes["lossless.flac"],
        json!({ "note": "formatNotInMusic", "format": "FLAC" })
    );
    assert_eq!(notes["bad.mp3"], json!({ "note": "notAddedByMusic" }));
    assert_eq!(
        notes["Mixed"],
        json!({ "note": "playlist", "change": "created", "tracks": 1, "musicLists": null, "notInMusic": 2 })
    );
}

// Bug: two playlists of the same name in one folder shared their log row, so a resumed sync
// skipped the second as already done
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn playlists_of_the_same_name_both_sync_after_a_resume() {
    let _g = isolated();
    let d = TestDir::new("exp_music_same");
    let app = app(&d);
    let files = tracks(&d, &["x.mp3", "y.mp3"]);
    let first = node("playlist", "Same", None);
    let second = node("playlist", "Same", None);
    playlists::add_tracks(&first, &files[..1]).unwrap();
    playlists::add_tracks(&second, &files[1..]).unwrap();
    let fake = Arc::new(FakeMusic {
        playlist_delay_ms: 300,
        ..Default::default()
    });
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music same", &[&first, &second]), &deps);
    let before = app.events.of("exportDone").len();
    assert!(export::sync_with(&app.ctx, &id, false, deps.clone()).is_none());
    let deadline = Instant::now() + Duration::from_secs(10);
    while fake.playlists_set.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    export::stop(&app.ctx);
    let s = done(&app, before + 1).await;
    assert_eq!(s["result"], "stopped", "{s}");
    let job = s["jobId"].as_str().unwrap().to_string();
    let req = app.ctx.tool_jobs.with(|s| s.request(&job)).unwrap().unwrap();
    let before = app.events.of("exportDone").len();
    assert!(export::resume_with(&app.ctx, &job, serde_json::from_value(req).unwrap(), deps.clone()).is_none());
    assert_eq!(done(&app, before + 1).await["result"], "completed");
    let lists: Vec<usize> = {
        let s = fake.state.lock().unwrap_or_else(PoisonError::into_inner);
        let mut v: Vec<usize> = s
            .playlists
            .values()
            .filter(|p| p.name == "Same")
            .map(|p| p.tracks.len())
            .collect();
        v.sort();
        v
    };
    assert_eq!(lists, [1, 1], "both playlists, each with its track");
}

// Bug: when Music could not say which tracks it still has, they were taken as there: one deleted
// in Music since was left out of its playlist
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tracks_music_could_not_check_are_found_again() {
    let _g = isolated();
    let d = TestDir::new("exp_music_exist");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination("Apple Music exist", &[&t.warmup]), &deps);
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    // The user deletes the track in Music (it leaves its playlists too)
    {
        let mut s = fake.state.lock().unwrap_or_else(PoisonError::into_inner);
        s.tracks.clear();
        for p in s.playlists.values_mut() {
            p.tracks.clear();
        }
        s.fail_exist = 1;
    }
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["problems"].as_array().map(Vec::len)),
        (Some("completed"), Some(0)),
        "{s}"
    );
    assert_eq!(fake.paths_of("Warmup"), ["a.mp3"]);
}

// A destination keeps its type: M3U files and Music playlists are not the same items
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_destination_keeps_its_type() {
    let _g = isolated();
    let d = TestDir::new("exp_kind");
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let id = save(&app, m3u_destination("M3U kind", &d.join("lists"), &[&t.warmup]), &deps);
    let mut music = music_destination("M3U kind", &[&t.warmup]);
    music.id = id.clone();
    let v = export::save_with(&app.ctx, music, &deps);
    assert_eq!(
        (v["action"].as_str(), v["reason"].as_str()),
        (Some("exportRefused"), Some("kindChanged")),
        "{v}"
    );
    assert_eq!(view(&app, &id, &deps)["destination"]["kind"], "m3u");
}

// Bug: moving an M3U destination to another folder left its lists behind in the old one, and the
// new folder looked already synced
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_destination_moved_to_another_folder_cleans_the_old_one() {
    let _g = isolated();
    let d = TestDir::new("exp_moved");
    let app = app(&d);
    let t = tree(&d);
    let (old, new) = (d.join("old"), d.join("new"));
    let (deps, _) = local_deps(&d);
    let mut dest = m3u_destination("M3U moved", &old, &[&t.sets, &t.warmup]);
    let id = save(&app, dest.clone(), &deps);
    assert_eq!(sync(&app, &id, false, &deps).await["created"], 3);
    // The user's own file there, and one of ours they edited
    std::fs::write(old.join("Mine.m3u8"), "mine").unwrap();
    std::fs::write(old.join("Warmup.m3u8"), "edited").unwrap();

    dest.id = id.clone();
    dest.m3u.as_mut().unwrap().folder = new.clone();
    save(&app, dest.clone(), &deps);
    let v = view(&app, &id, &deps);
    assert_eq!(
        v["changes"].as_array().map(Vec::len),
        Some(3),
        "the new folder has nothing yet: {v}"
    );
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["created"].as_u64(), s["removed"].as_u64()),
        (Some(3), Some(2)),
        "{s}"
    );
    assert_eq!(s["problems"][0]["cause"], "editedByUser", "{s}");
    assert_eq!(
        waxlab_test_support::list_names(&new.join("Sets")),
        ["Friday.m3u8", "Saturday.m3u8"]
    );
    // Ours went to the trash; theirs and the edited one stay, the empty Sets folder too
    assert_eq!(
        waxlab_test_support::list_names(&old),
        ["Mine.m3u8", "Sets", "Warmup.m3u8"]
    );
    assert!(waxlab_test_support::list_names(&old.join("Sets")).is_empty());
    assert_eq!(read(&old.join("Warmup.m3u8")), "edited");
    let v = view(&app, &id, &deps);
    assert_eq!(
        (v["state"].as_str(), v["changes"].as_array().map(Vec::len)),
        (Some("warnings"), Some(0)),
        "{v}"
    );
    // Done once: the old folder is not looked at again
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["removed"].as_u64(), s["problems"].as_array().map(Vec::len)),
        (Some(0), Some(0)),
        "{s}"
    );

    // Moved back before a sync: the old folder is its own again, nothing is trashed
    dest.m3u.as_mut().unwrap().folder = old.clone();
    save(&app, dest.clone(), &deps);
    dest.m3u.as_mut().unwrap().folder = new.clone();
    save(&app, dest, &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["unchanged"].as_u64(), s["removed"].as_u64()),
        (Some(3), Some(0)),
        "{s}"
    );
    assert_eq!(
        waxlab_test_support::list_names(&new.join("Sets")),
        ["Friday.m3u8", "Saturday.m3u8"]
    );
}

// A stopped sync resumes only when no other batch is running
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_resume_waits_for_another_batch() {
    let _g = isolated();
    let d = TestDir::new("exp_resume_busy");
    let app = app(&d);
    let t = tree(&d);
    let (deps, _) = local_deps(&d);
    let id = save(&app, m3u_destination("M3U busy", &d.join("lists"), &[&t.warmup]), &deps);
    let job = sync(&app, &id, false, &deps).await["jobId"]
        .as_str()
        .unwrap()
        .to_string();
    let other = app
        .ctx
        .jobs
        .begin(
            waxlab_app::jobs::JobKind::Standardize,
            waxlab_app::jobs::Policy::Exclusive,
        )
        .unwrap();
    let running = other.run().await;
    let request = serde_json::from_value(json!({ "destination": id })).unwrap();
    let refused = export::resume_with(&app.ctx, &job, request, deps.clone());
    assert_eq!(refused.map(|v| v["reason"].clone()), Some(json!("busy")));
    drop(running);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_smart_playlist_is_exported_as_a_plain_list_of_its_tracks_now() {
    let _g = isolated();
    let d = TestDir::new("exp_smart");
    let app = app(&d);
    let t = tree(&d);
    // Indexed like a scan does: only c is at 128 BPM
    index_library(&d, &t.files, |i| if i == 2 { 128.0 } else { 90.0 });
    let rules =
        json!({ "matchMode": "all", "rules": [{ "field": "bpm", "op": "between", "value": "125", "value2": "130" }] });
    let n: NewNode = serde_json::from_value(json!({
        "parentId": null, "kind": "smart", "name": "Peak", "smartLimit": null, "smartRulesJson": rules.to_string()
    }))
    .unwrap();
    let smart = playlists::create(n).unwrap()["node"]["nodeId"]
        .as_str()
        .unwrap()
        .to_string();
    let out = d.join("lists");
    let (deps, _) = local_deps(&d);
    let id = save(&app, m3u_destination("M3U smart", &out, &[&smart]), &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    let text = read(&out.join("Peak.m3u8"));
    let lines: Vec<&str> = text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).collect();
    assert_eq!(lines, [t.files[2].to_string_lossy()], "{text}");
}

/// Bug found while writing the e2e: a renamed (or moved) playlist left its old M3U file behind,
/// still listed in the manifest
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_renamed_or_moved_playlist_moves_its_file_and_trashes_the_old_one() {
    let _g = isolated();
    let d = TestDir::new("exp_rename");
    let app = app(&d);
    let t = tree(&d);
    let out = d.join("lists");
    let (deps, trash) = local_deps(&d);
    let id = save(&app, m3u_destination("M3U rename", &out, &[&t.sets, &t.warmup]), &deps);
    sync(&app, &id, false, &deps).await;

    let rename: playlists::NodeUpdate =
        serde_json::from_value(json!({ "nodeId": t.warmup, "name": "Opening" })).unwrap();
    playlists::update(rename).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    assert!(out.join("Opening.m3u8").exists());
    assert!(!out.join("Warmup.m3u8").exists());
    assert_eq!(trash.trashed(), ["Warmup.m3u8"]);

    // Moved into a folder inside the chosen one (still chosen), after the user edited the old
    // file: the new one is written, the old one stays, reported
    std::fs::write(out.join("Sets").join("Friday.m3u8"), "#EXTM3U\nmine\n").unwrap();
    let archive = node("folder", "Archive", Some(&t.sets));
    let moved: playlists::NodeUpdate =
        serde_json::from_value(json!({ "nodeId": t.friday, "parentId": archive })).unwrap();
    playlists::update(moved).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert!(out.join("Sets").join("Archive").join("Friday.m3u8").exists(), "{s}");
    assert_eq!(read(&out.join("Sets").join("Friday.m3u8")), "#EXTM3U\nmine\n");
    assert_eq!(s["problems"][0]["cause"], "editedByUser", "{s}");
    let manifest = read(&out.join(".waxlab-export.json"));
    assert!(
        !manifest.contains("Warmup.m3u8") && !manifest.contains("Sets/Friday.m3u8"),
        "{manifest}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_whole_library_goes_along_with_playlists_or_alone_but_not_nothing() {
    let _g = isolated();
    let d = TestDir::new("exp_both");
    let app = app(&d);
    let t = tree(&d);
    index_library(&d, &t.files, |_| 120.0);
    let out = d.join("lists");
    let (deps, _) = local_deps(&d);
    let mut both = m3u_destination("M3U both", &out, &[&t.warmup]);
    both.selection.library = true;
    let id = save(&app, both, &deps);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["created"].as_u64()),
        (Some("completed"), Some(2)),
        "{s}"
    );
    // The library list holds every library track; the playlist its own
    let lines = |p: &Path| read(p).lines().filter(|l| !l.starts_with('#') && !l.is_empty()).count();
    assert_eq!(lines(&out.join("Library.m3u8")), 3);
    assert_eq!(lines(&out.join("Warmup.m3u8")), 1);

    // The library alone; nothing at all is refused
    let mut alone = m3u_destination("M3U library", &d.join("lists2"), &[]);
    alone.selection = Selection {
        library: true,
        playlists: PlaylistChoice::None,
    };
    let id = save(&app, alone, &deps);
    sync(&app, &id, false, &deps).await;
    assert_eq!(
        waxlab_test_support::list_names(&d.join("lists2")),
        [".waxlab-export.json", "Library.m3u8"]
    );
    let none = m3u_destination("M3U none", &d.join("lists3"), &[]);
    assert_eq!(export::save_with(&app.ctx, none, &deps)["reason"], "nothingChosen");

    // Bug: Music with the library chosen but no library playlist showed a change it never makes
    let fake = Arc::new(FakeMusic::default());
    let mdeps = music_deps(&d, &fake);
    let mut music = music_destination("Apple Music library", &[&t.warmup]);
    music.selection.library = true;
    music.music.as_mut().unwrap().library_playlist = false;
    let id = save(&app, music, &mdeps);
    let s = sync(&app, &id, false, &mdeps).await;
    assert_eq!(
        (s["result"].as_str(), s["created"].as_u64()),
        (Some("completed"), Some(1)),
        "{s}"
    );
    assert_eq!(
        fake.state.lock().unwrap_or_else(PoisonError::into_inner).tracks.len(),
        3
    );
    let v = view(&app, &id, &mdeps);
    assert_eq!(
        (v["state"].as_str(), v["changes"].as_array().map(Vec::len)),
        (Some("upToDate"), Some(0)),
        "{v}"
    );
    let rows = export::preview(&id)["rows"].clone();
    assert!(rows.as_array().unwrap().iter().all(|r| r["action"] == "keep"), "{rows}");
}

// ---- Apple Music at scale (spec docs/specs/export-music-scale.md) ----

impl FakeMusic {
    /// What the counters say, reset: (tracks appended, tracks_exist calls, count calls)
    fn cost(&self) -> (usize, usize, usize) {
        (
            self.appended.swap(0, Ordering::SeqCst),
            self.exist_calls.swap(0, Ordering::SeqCst),
            self.counts.swap(0, Ordering::SeqCst),
        )
    }

    /// The user deletes the track of `file` in Music: it leaves its playlists too
    fn delete_in_music(&self, file: &str) {
        let mut s = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let ids: Vec<String> = s
            .tracks
            .iter()
            .filter(|(_, p)| p.ends_with(file))
            .map(|(i, _)| i.clone())
            .collect();
        for i in &ids {
            s.tracks.remove(i);
        }
        for p in s.playlists.values_mut() {
            p.tracks.retain(|t| !ids.contains(t));
        }
    }
}

/// A Music destination of "Sets" (Friday a, b; Saturday c) synced once; its counters at zero
async fn synced_sets(name: &str) -> (TestDir, TestApp, Tree, Arc<FakeMusic>, Deps, String) {
    let d = TestDir::new(name);
    let app = app(&d);
    let t = tree(&d);
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let id = save(&app, music_destination(name, &[&t.sets]), &deps);
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    fake.cost();
    (d, app, t, fake, deps, id)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_sync_with_no_changes_checks_and_appends_nothing() {
    let _g = isolated();
    let (_d, app, _t, fake, deps, id) = synced_sets("exp_scale_same").await;
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["unchanged"].as_u64()),
        (Some("completed"), Some(2)),
        "{s}"
    );
    // One count per playlist, nothing else: the cost does not grow with the library
    assert_eq!(fake.cost(), (0, 0, 2));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_track_added_at_the_end_is_the_only_one_sent() {
    let _g = isolated();
    let (_d, app, t, fake, deps, id) = synced_sets("exp_scale_append").await;
    playlists::add_tracks(&t.friday, &t.files[2..]).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["updated"].as_u64()),
        (Some("completed"), Some(1)),
        "{s}"
    );
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3", "c.mp3"]);
    assert_eq!(fake.cost().0, 1, "only the new track");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn removed_or_reordered_tracks_refill_the_playlist_once() {
    let _g = isolated();
    let (_d, app, t, fake, deps, id) = synced_sets("exp_scale_refill").await;
    // Friday: b moved before a, and c added
    let items = waxlab_app::similarity::playlists::get_tracks(&t.friday).unwrap();
    let order = vec![items[1].item_id.clone(), items[0].item_id.clone()];
    playlists::reorder_items(&t.friday, &order).unwrap();
    playlists::add_tracks(&t.friday, &t.files[2..]).unwrap();
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert_eq!(
        fake.paths_of("Friday"),
        ["b.mp3", "a.mp3", "c.mp3"],
        "in order, none twice"
    );
    assert_eq!(fake.cost().0, 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_playlist_edited_in_music_or_written_halfway_is_filled_again() {
    let _g = isolated();
    let (_d, app, t, fake, deps, id) = synced_sets("exp_scale_edited").await;
    // The user adds Saturday's track to Friday in Music (a stopped append leaves the same: a
    // count that differs from what the sync wrote)
    {
        let mut s = fake.state.lock().unwrap_or_else(PoisonError::into_inner);
        let c = s.playlists.values().find(|p| p.name == "Saturday").unwrap().tracks[0].clone();
        s.playlists
            .values_mut()
            .find(|p| p.name == "Friday")
            .unwrap()
            .tracks
            .push(c);
    }
    playlists::add_tracks(&t.friday, &t.files[2..]).unwrap();
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert_eq!(
        fake.paths_of("Friday"),
        ["a.mp3", "b.mp3", "c.mp3"],
        "never appended twice"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_track_deleted_in_music_is_added_again_where_it_is_listed() {
    let _g = isolated();
    let (_d, app, _t, fake, deps, id) = synced_sets("exp_scale_deleted").await;
    fake.delete_in_music("a.mp3");
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["problems"].as_array().map(Vec::len)),
        (Some("completed"), Some(0)),
        "{s}"
    );
    assert_eq!(fake.paths_of("Friday"), ["a.mp3", "b.mp3"]);
    // Checked for Friday only (Saturday lists what it should)
    let (_, exist, _) = fake.cost();
    assert_eq!(exist, 1);
    // The new id is kept: the next sync has nothing to do
    assert_eq!(sync(&app, &id, false, &deps).await["unchanged"], 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_track_music_refuses_again_is_left_out_and_reported_once() {
    let _g = isolated();
    let (_d, app, _t, fake, deps, id) = synced_sets("exp_scale_refused").await;
    fake.delete_in_music("a.mp3");
    fake.state.lock().unwrap_or_else(PoisonError::into_inner).refuse = vec!["a.mp3".into()];
    let adds = fake.adds.load(Ordering::SeqCst);
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["problems"].as_array().map(Vec::len), Some(1), "{s}");
    assert_eq!(fake.paths_of("Friday"), ["b.mp3"]);
    assert_eq!(fake.adds.load(Ordering::SeqCst) - adds, 1, "asked once, no loop");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_track_is_checked_weekly_or_on_demand_and_not_otherwise() {
    let _g = isolated();
    let (_d, app, _t, fake, deps, id) = synced_sets("exp_scale_full").await;
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert_eq!(fake.cost().1, 0, "checked at the first sync, not again within the week");

    // On demand
    assert!(export::full_check_with(&app.ctx, &id, deps.clone()).is_none());
    assert_eq!(done(&app, 3).await["result"], "completed");
    assert!(fake.cost().1 > 0);

    // A week later
    waxlab_app::similarity::db::with_db(|db| {
        db.conn.execute(
            "UPDATE export_music_state SET last_full_check = last_full_check - 8 * 86400",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert!(fake.cost().1 > 0);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_store_without_the_playlists_lists_keeps_them_and_then_diffs() {
    let _g = isolated();
    let (_d, app, t, fake, deps, id) = synced_sets("exp_scale_old_store").await;
    // As a store from before the lists were kept
    waxlab_app::similarity::db::with_db(|db| {
        db.conn.execute("DELETE FROM export_music_playlists", [])?;
        Ok(())
    })
    .unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["unchanged"], 2, "{s}");
    assert_eq!(
        fake.cost().0,
        0,
        "the same paths and count: nothing sent, the lists recorded"
    );
    playlists::add_tracks(&t.friday, &t.files[2..]).unwrap();
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert_eq!(fake.cost().0, 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_library_playlist_keeps_the_order_tracks_joined() {
    let _g = isolated();
    let d = TestDir::new("exp_scale_library");
    let app = app(&d);
    let t = tree(&d);
    // Indexed with titles T0..T2 by artist "A": the library lists them T0, T1, T2
    index_library(&d, &t.files[1..], |_| 120.0);
    let fake = Arc::new(FakeMusic::default());
    let deps = music_deps(&d, &fake);
    let mut dest = music_destination("Apple Music joined", &[]);
    dest.selection = Selection {
        library: true,
        playlists: PlaylistChoice::None,
    };
    let id = save(&app, dest, &deps);
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert_eq!(fake.paths_of("Library"), ["b.mp3", "c.mp3"]);
    fake.cost();
    // a.mp3 joins the library; it sorts first there, but is added at the end in Music
    index_library(&d, &t.files[..1], |_| 120.0);
    assert_eq!(sync(&app, &id, false, &deps).await["result"], "completed");
    assert_eq!(fake.paths_of("Library"), ["b.mp3", "c.mp3", "a.mp3"]);
    assert_eq!(fake.cost().0, 1);
}

// ---------------------------------------------------------------------------------------------
// Backups (spec docs/specs/backups.md): copy folders kept as exact mirrors of a reference folder
// ---------------------------------------------------------------------------------------------

use waxlab_app::export::{BackupOptions, Compare};

fn backup_destination(name: &str, reference: &Path, copies: &[PathBuf]) -> ExportDestination {
    ExportDestination {
        id: String::new(),
        name: name.into(),
        kind: DestinationKind::Backup,
        selection: Selection {
            library: false,
            playlists: PlaylistChoice::None,
        },
        m3u: None,
        music: None,
        backup: Some(BackupOptions {
            reference: reference.to_path_buf(),
            copies: copies.to_vec(),
            compare: Compare::SizeDate,
            verify: true,
            permanent: false,
        }),
    }
}

fn put(p: &Path, content: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

/// Every file under `root` (relative path → content), the backup's own files left out
fn files(root: &Path) -> std::collections::BTreeMap<String, String> {
    let mut out = std::collections::BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if name == ".waxlab-backup" || name == ".waxlab-backup-removed" {
                continue;
            }
            if p.is_dir() {
                pending.push(p);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read_to_string(&p).unwrap_or_default());
            }
        }
    }
    out
}

/// A backup sync confirmed by the user; the summary
async fn sync_confirmed(app: &TestApp, id: &str, deps: &Deps) -> Value {
    let before = app.events.of("exportDone").len();
    let started = export::sync_confirmed_with(&app.ctx, id, deps.clone());
    assert!(started.is_none(), "{started:?}");
    done(app, before + 1).await
}

fn causes(s: &Value) -> Vec<String> {
    s["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["cause"].as_str().unwrap().to_string())
        .collect()
}

/// A reference with two files in folders, ten more (so one removal stays under the 20% guard)
/// and an empty folder
fn reference(d: &TestDir) -> PathBuf {
    let r = d.join("reference");
    put(&r.join("a.mp3"), "a1");
    put(&r.join("Sub/b.mp3"), "b1");
    for i in 0..10 {
        put(&r.join(format!("pad/{i}.mp3")), "p");
    }
    put(&r.join(".DS_Store"), "junk");
    std::fs::create_dir_all(r.join("Empty")).unwrap();
    r
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn backup_mirrors_the_reference_into_every_copy_then_only_what_changed() {
    let _g = isolated();
    let d = TestDir::new("bk_mirror");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = reference(&d);
    let (c1, c2) = (d.join("usb1/Music"), d.join("usb2"));
    std::fs::create_dir_all(d.join("usb1")).unwrap();
    std::fs::create_dir_all(&c2).unwrap();
    let id = save(&app, backup_destination("Backup", &r, &[c1.clone(), c2.clone()]), &deps);
    assert_eq!(view(&app, &id, &deps)["copies"][0]["state"], "new");

    // A folder that is not there yet is made (its parent is); nothing waits for confirmation
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["result"].as_str(), s["created"].as_u64()),
        (Some("completed"), Some(24)),
        "{s}"
    );
    let want = files(&r);
    assert!(!want.contains_key(".DS_Store") || files(&c1).get(".DS_Store").is_none());
    for c in [&c1, &c2] {
        let mut expected = want.clone();
        expected.remove(".DS_Store");
        assert_eq!(files(c), expected);
        assert!(c.join("Empty").is_dir(), "an empty folder is mirrored too");
        assert!(c.join(".waxlab-backup").is_file(), "the copy knows its backup");
    }
    assert_eq!(view(&app, &id, &deps)["copies"][1]["state"], "ready");

    // A changed, a removed and a new file: only those change, the removed one goes to the trash
    std::thread::sleep(Duration::from_millis(1100));
    put(&r.join("a.mp3"), "a2 longer");
    std::fs::remove_file(r.join("Sub/b.mp3")).unwrap();
    put(&r.join("New/c.mp3"), "c1");
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["created"].as_u64(), s["updated"].as_u64(), s["removed"].as_u64()),
        (Some(2), Some(2), Some(2)),
        "{s}"
    );
    for c in [&c1, &c2] {
        assert_eq!(read(&c.join("a.mp3")), "a2 longer");
        assert!(!c.join("Sub/b.mp3").exists() && c.join("Sub").is_dir());
        assert_eq!(read(&c.join("New/c.mp3")), "c1");
    }
    assert_eq!(trash.trashed().len(), 2, "{:?}", trash.trashed());
    assert_eq!(read(&r.join("a.mp3")), "a2 longer", "the reference is never written");

    // Nothing changed: nothing written
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (
            s["created"].as_u64(),
            s["updated"].as_u64(),
            s["removed"].as_u64(),
            s["unchanged"].as_u64()
        ),
        (Some(0), Some(0), Some(0), Some(24)),
        "{s}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_first_sync_over_other_files_and_many_removals_wait_for_confirmation() {
    let _g = isolated();
    let d = TestDir::new("bk_confirm");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = reference(&d);
    let c = d.join("copy");
    put(&c.join("mine.mp3"), "not in the reference");
    let id = save(&app, backup_destination("Backup confirm", &r, &[c.clone()]), &deps);

    // The preview says why it waits and lists what would go
    let p = export::preview_with(&id, &deps);
    assert_eq!(p["action"], "exportBackupPreview", "{p}");
    assert_eq!(p["copies"][0]["confirm"], "firstSync");
    assert_eq!(
        (p["copies"][0]["create"].as_u64(), p["copies"][0]["remove"].as_u64()),
        (Some(12), Some(1))
    );
    assert!(p["copies"][0]["samples"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["action"] == "remove" && s["path"] == "mine.mp3"));

    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(causes(&s), ["needsConfirmation"], "{s}");
    assert_eq!(files(&c).len(), 1, "the copy is left as it was");
    assert!(!c.join(".waxlab-backup").exists());

    let s = sync_confirmed(&app, &id, &deps).await;
    assert_eq!(
        (s["created"].as_u64(), s["removed"].as_u64()),
        (Some(12), Some(1)),
        "{s}"
    );
    assert_eq!(trash.trashed(), ["mine.mp3"]);

    // Most of the reference gone (a bad move, a half copy): the copy waits again
    for i in 0..8 {
        put(&r.join(format!("more/{i}.mp3")), "x");
    }
    sync(&app, &id, false, &deps).await;
    std::fs::remove_dir_all(r.join("more")).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(causes(&s), ["needsConfirmation"], "{s}");
    assert_eq!(files(&c).len(), 20);
    assert_eq!(export::preview_with(&id, &deps)["copies"][0]["confirm"], "manyRemovals");
    let s = sync_confirmed(&app, &id, &deps).await;
    assert_eq!(s["removed"].as_u64(), Some(8), "{s}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_or_empty_reference_removes_nothing() {
    let _g = isolated();
    let d = TestDir::new("bk_reference");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = reference(&d);
    let c = d.join("copy");
    let id = save(&app, backup_destination("Backup ref", &r, &[c.clone()]), &deps);
    sync(&app, &id, false, &deps).await;
    let before = files(&c);

    // Emptied (a drive not mounted under it, everything moved away): fails, the copy stays
    std::fs::remove_file(r.join("a.mp3")).unwrap();
    std::fs::remove_file(r.join("Sub/b.mp3")).unwrap();
    std::fs::remove_dir_all(r.join("pad")).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "failed", "{s}");
    assert_eq!(causes(&s), ["referenceEmpty"]);
    assert_eq!(export::preview_with(&id, &deps)["refused"], "referenceEmpty");
    // Even confirmed
    let s = sync_confirmed(&app, &id, &deps).await;
    assert_eq!(s["result"], "failed", "{s}");
    assert_eq!(files(&c), before);

    // Gone: the destination is unavailable and does not start
    std::fs::remove_dir_all(&r).unwrap();
    assert_eq!(view(&app, &id, &deps)["unavailable"], "referenceGone");
    let refused = export::sync_with(&app.ctx, &id, false, deps.clone()).unwrap();
    assert_eq!(refused["reason"], "unavailable");
    assert_eq!(files(&c), before);
    assert!(trash.trashed().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_folder_at_the_same_place_is_not_mirrored_without_confirmation() {
    let _g = isolated();
    let d = TestDir::new("bk_other");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = reference(&d);
    let (c, unplugged) = (d.join("usb/Music"), d.join("gone/Music"));
    std::fs::create_dir_all(d.join("usb")).unwrap();
    let id = save(
        &app,
        backup_destination("Backup other", &r, &[c.clone(), unplugged.clone()]),
        &deps,
    );
    let s = sync(&app, &id, false, &deps).await;
    // The drive of the second copy is not plugged in: the first one still syncs
    assert_eq!(causes(&s), ["copyUnavailable"], "{s}");
    assert_eq!(s["created"].as_u64(), Some(12));
    assert_eq!(view(&app, &id, &deps)["copies"][1]["state"], "unplugged");

    // Another drive mounted at the same place, with a "Music" folder of its own
    std::fs::remove_dir_all(&c).unwrap();
    put(&c.join("someone else.mp3"), "theirs");
    assert_eq!(view(&app, &id, &deps)["copies"][0]["state"], "otherFolder");
    assert_eq!(export::preview_with(&id, &deps)["copies"][0]["confirm"], "otherFolder");
    let s = sync(&app, &id, false, &deps).await;
    assert!(causes(&s).contains(&"needsConfirmation".to_string()), "{s}");
    assert_eq!(read(&c.join("someone else.mp3")), "theirs");
    assert!(trash.trashed().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failure_midway_keeps_the_old_files_and_holds_the_removals() {
    let _g = isolated();
    let d = TestDir::new("bk_fail");
    let app = app(&d);
    let (ok, trash) = local_deps(&d);
    let r = reference(&d);
    let c = d.join("copy");
    let id = save(&app, backup_destination("Backup fail", &r, &[c.clone()]), &ok);
    sync(&app, &id, false, &ok).await;
    std::thread::sleep(Duration::from_millis(1100));
    put(&r.join("a.mp3"), "a2 changed");
    put(&r.join("z.mp3"), "z new");
    std::fs::remove_file(r.join("Sub/b.mp3")).unwrap();

    // The disk fills up on the first copy
    let full: Arc<dyn FileSystem> = Arc::new(FaultFs::new(LocalTrash::new(d.join("trash"))).fail_on(
        Op::CopyFile,
        1,
        std::io::ErrorKind::StorageFull,
    ));
    let deps = Deps { fs: full, music: None };
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["failed"].as_u64(), Some(1), "{s}");
    assert!(causes(&s).contains(&"removalsHeld".to_string()), "{s}");
    assert!(
        c.join("Sub/b.mp3").exists(),
        "nothing removed from a copy that is not complete"
    );
    let names = waxlab_test_support::list_names(&c);
    assert!(names.iter().all(|n| !waxlab_fs::is_temp_name(n)), "{names:?}");
    assert!(trash.trashed().is_empty());

    // A copy that a failing drive corrupts: caught when read back, the old file kept
    let bad: Arc<dyn FileSystem> = Arc::new(FaultFs::new(LocalTrash::new(d.join("trash"))).corrupt_copy(1));
    let deps = Deps { fs: bad, music: None };
    let s = sync(&app, &id, false, &deps).await;
    assert!(causes(&s).contains(&"checksumMismatch".to_string()), "{s}");
    assert!(c.join("Sub/b.mp3").exists());
    let a = read(&c.join("a.mp3"));
    assert!(
        a == "a1" || a == "a2 changed",
        "never a corrupt file under the name: {a}"
    );

    // The next sync completes it
    let s = sync(&app, &id, false, &ok).await;
    assert_eq!((s["failed"].as_u64(), s["removed"].as_u64()), (Some(0), Some(1)), "{s}");
    assert_eq!(read(&c.join("a.mp3")), "a2 changed");
    assert_eq!(read(&c.join("z.mp3")), "z new");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drive_without_a_trash_keeps_removed_files_and_permanent_deletes_them() {
    let _g = isolated();
    let d = TestDir::new("bk_notrash");
    let app = app(&d);
    let usb = Arc::new(LocalTrash::without_trash(d.join("trash")));
    let deps = Deps { fs: usb, music: None };
    let r = reference(&d);
    let c = d.join("copy");
    let mut dest = backup_destination("Backup usb", &r, &[c.clone()]);
    let id = save(&app, dest.clone(), &deps);
    sync(&app, &id, false, &deps).await;

    std::fs::remove_file(r.join("Sub/b.mp3")).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["removed"].as_u64(), Some(1), "{s}");
    assert!(!c.join("Sub/b.mp3").exists());
    assert_eq!(read(&c.join(".waxlab-backup-removed/Sub/b.mp3")), "b1");
    let v = view(&app, &id, &deps);
    assert_eq!(
        (
            v["copies"][0]["removedFiles"].as_u64(),
            v["copies"][0]["removedBytes"].as_u64()
        ),
        (Some(1), Some(2))
    );
    // The removed-files folder is neither copied nor removed by later syncs
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["removed"].as_u64(), s["created"].as_u64()),
        (Some(0), Some(0)),
        "{s}"
    );
    let v = export::backup_empty_removed_with(&app.ctx, &id, &deps);
    assert_eq!(v["action"], "exportDestinations", "{v}");
    assert!(!c.join(".waxlab-backup-removed").exists());

    // Deleted for good when the backup says so
    dest.id = id.clone();
    dest.backup.as_mut().unwrap().permanent = true;
    save(&app, dest, &deps);
    std::fs::remove_file(r.join("a.mp3")).unwrap();
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["removed"].as_u64(), Some(1), "{s}");
    assert!(!c.join("a.mp3").exists() && !c.join(".waxlab-backup-removed").exists());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stopped_backup_removes_nothing_and_the_next_sync_completes_it() {
    let _g = isolated();
    let d = TestDir::new("bk_stop");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = d.join("reference");
    for i in 0..600 {
        put(&r.join(format!("t{i:03}.mp3")), "x");
    }
    let c = d.join("copy");
    put(&c.join("old.mp3"), "o");
    let id = save(&app, backup_destination("Backup stop", &r, &[c.clone()]), &deps);

    let before = app.events.of("exportDone").len();
    assert!(export::sync_confirmed_with(&app.ctx, &id, deps.clone()).is_none());
    let deadline = Instant::now() + Duration::from_secs(10);
    while !c.join("t000.mp3").exists() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    export::stop(&app.ctx);
    let s = done(&app, before + 1).await;
    assert_eq!(s["result"], "stopped", "{s}");
    let copied = files(&c).len();
    assert!(c.join("old.mp3").exists(), "removals come last: not reached");
    assert!(copied < 601, "{copied}");
    assert!(trash.trashed().is_empty());

    let s = sync_confirmed(&app, &id, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    assert_eq!(files(&c).len(), 600);
    assert_eq!(trash.trashed(), ["old.mp3"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unsafe_backup_folders_are_refused_when_saved() {
    let _g = isolated();
    let d = TestDir::new("bk_rules");
    let app = app(&d);
    let (deps, _) = local_deps(&d);
    let r = reference(&d);
    let refused = |dest: ExportDestination| export::save_with(&app.ctx, dest, &deps)["reason"].clone();
    assert_eq!(refused(backup_destination("x", &r, &[])), "noCopies");
    assert_eq!(
        refused(backup_destination("x", Path::new("rel"), &[d.join("c")])),
        "noReference"
    );
    for bad in [r.clone(), r.join("Sub"), d.path().to_path_buf(), PathBuf::from("/")] {
        assert_eq!(
            refused(backup_destination("x", &r, &[bad.clone()])),
            "unsafeFolder",
            "{bad:?}"
        );
    }
    assert_eq!(
        refused(backup_destination("x", &r, &[d.join("c"), d.join("c/inner")])),
        "unsafeFolder"
    );
    // Another destination's folders
    save(&app, backup_destination("first", &r, &[d.join("c1")]), &deps);
    assert_eq!(refused(backup_destination("x", &r, &[d.join("c1/sub")])), "sameFolder");
    assert_eq!(
        refused(backup_destination("x", &d.join("c1"), &[d.join("c9")])),
        "sameFolder"
    );
    assert_eq!(
        refused(m3u_destination("lists", &d.join("c1/lists"), &["n"])),
        "sameFolder"
    );
    // A backup keeps its type
    let id = save(&app, backup_destination("second", &r, &[d.join("c2")]), &deps);
    let mut m3u = m3u_destination("lists", &d.join("lists"), &["n"]);
    m3u.id = id;
    assert_eq!(refused(m3u), "kindChanged");
}

/// The names of the entries right under `dir`, sorted (the spelling on disk, any case)
fn names(dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with(".waxlab-backup"))
        .collect();
    out.sort();
    out
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_name_changed_only_in_case_is_renamed_in_the_copy_never_removed() {
    // On a case-insensitive disk "a.mp3" and "A.mp3" are the same file: removing the old name
    // after copying the new one would delete the only copy. It is renamed in place instead.
    let _g = isolated();
    let d = TestDir::new("bk_case");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = reference(&d);
    let c = d.join("copy");
    let id = save(&app, backup_destination("Backup case", &r, &[c.clone()]), &deps);
    sync(&app, &id, false, &deps).await;

    let mut tmp = r.join("a.tmp");
    std::fs::rename(r.join("a.mp3"), &tmp).unwrap();
    std::fs::rename(&tmp, r.join("A.mp3")).unwrap();
    tmp = r.join("sub.tmp");
    std::fs::rename(r.join("Sub"), &tmp).unwrap();
    std::fs::rename(&tmp, r.join("SUB")).unwrap();

    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    assert_eq!(
        (s["created"].as_u64(), s["removed"].as_u64()),
        (Some(0), Some(0)),
        "{s}"
    );
    let top = names(&c);
    assert!(
        top.contains(&"A.mp3".to_string()) && !top.contains(&"a.mp3".to_string()),
        "{top:?}"
    );
    assert_eq!(read(&c.join("A.mp3")), "a1");
    // A folder keeps the copy's spelling (only files are renamed); its files are all there
    assert_eq!(read(&c.join("Sub/b.mp3")), "b1");
    assert!(trash.trashed().is_empty(), "{:?}", trash.trashed());

    // Nothing left to do
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(s["unchanged"].as_u64(), Some(12), "{s}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn comparing_by_content_finds_a_change_that_kept_the_size_and_the_date() {
    let _g = isolated();
    let d = TestDir::new("bk_content");
    let app = app(&d);
    let (deps, _trash) = local_deps(&d);
    let r = reference(&d);
    let c = d.join("copy");
    let mut dest = backup_destination("Backup content", &r, &[c.clone()]);
    let id = save(&app, dest.clone(), &deps);
    sync(&app, &id, false, &deps).await;

    // Same size, same date, other bytes (a tag editor that restores the date, bit rot)
    let a = r.join("a.mp3");
    let date = std::fs::metadata(&a).unwrap().modified().unwrap();
    std::fs::write(&a, "a9").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&a)
        .unwrap()
        .set_modified(date)
        .unwrap();

    // By size and date it looks unchanged
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["updated"].as_u64(), s["unchanged"].as_u64()),
        (Some(0), Some(12)),
        "{s}"
    );
    assert_eq!(read(&c.join("a.mp3")), "a1");

    // By content it is found and copied
    dest.id = id.clone();
    dest.backup.as_mut().unwrap().compare = Compare::Content;
    save(&app, dest, &deps);
    let p = export::preview_with(&id, &deps);
    assert_eq!(p["copies"][0]["update"].as_u64(), Some(1), "{p}");
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(
        (s["updated"].as_u64(), s["unchanged"].as_u64()),
        (Some(1), Some(11)),
        "{s}"
    );
    assert_eq!(read(&c.join("a.mp3")), "a9");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_folder_of_another_backup_waits_for_confirmation_then_becomes_ours() {
    let _g = isolated();
    let d = TestDir::new("bk_owner");
    let app = app(&d);
    let (deps, trash) = local_deps(&d);
    let r = reference(&d);
    let c = d.join("copy");
    // A copy of another backup (another computer, a deleted destination): same files plus one
    for (rel, content) in files(&r) {
        put(&c.join(rel), &content);
    }
    put(&c.join("theirs.mp3"), "kept until confirmed");
    put(&c.join(".waxlab-backup"), r#"{"backup":"another-backup"}"#);
    let id = save(&app, backup_destination("Backup owner", &r, &[c.clone()]), &deps);

    assert_eq!(view(&app, &id, &deps)["copies"][0]["state"], "otherFolder");
    assert_eq!(export::preview_with(&id, &deps)["copies"][0]["confirm"], "otherFolder");
    let s = sync(&app, &id, false, &deps).await;
    assert_eq!(causes(&s), ["needsConfirmation"], "{s}");
    assert_eq!(read(&c.join("theirs.mp3")), "kept until confirmed");
    assert!(
        read(&c.join(".waxlab-backup")).contains("another-backup"),
        "the marker is not taken"
    );

    let s = sync_confirmed(&app, &id, &deps).await;
    assert_eq!(s["result"], "completed", "{s}");
    assert_eq!(trash.trashed(), ["theirs.mp3"]);
    assert!(read(&c.join(".waxlab-backup")).contains(&id));
    assert_eq!(view(&app, &id, &deps)["copies"][0]["state"], "ready");
    // Ours now: the next sync needs no confirmation
    let s = sync(&app, &id, false, &deps).await;
    assert!(causes(&s).is_empty(), "{s}");
}
