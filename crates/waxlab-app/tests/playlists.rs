//! Playlists use case (task 3.13): the tree, items, M3U export / import, and that deleting
//! playlists never touches audio files. The database is process-wide: tests take a lock and use
//! a temporary data folder.

use serde_json::{json, Value};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use waxlab_app::playlists::{self, NewNode, NodeUpdate};
use waxlab_app::testing::TestApp;
use waxlab_fs::{FaultFs, Op, RealFs};
use waxlab_test_support::{list_names, TestDir};

fn isolated() -> MutexGuard<'static, ()> {
    static DATA: OnceLock<TestDir> = OnceLock::new();
    static LOCK: Mutex<()> = Mutex::new(());
    DATA.get_or_init(|| {
        let d = TestDir::new("playlists_data");
        std::env::set_var("WAXLAB_DATA_DIR", d.path());
        d
    });
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn node(kind: &str, name: &str, parent: Option<&str>) -> NewNode {
    serde_json::from_value(json!({ "parentId": parent, "kind": kind, "name": name, "smartLimit": null })).unwrap()
}

fn id(v: &Value) -> String {
    v["node"]["nodeId"]
        .as_str()
        .or(v["node"]["id"].as_str())
        .unwrap()
        .to_string()
}

fn track_names(v: &Value) -> Vec<String> {
    v["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            let p = t["path"].as_str().or(t["absPath"].as_str()).unwrap_or_default();
            Path::new(p).file_name().unwrap().to_string_lossy().to_string()
        })
        .collect()
}

fn files(d: &TestDir, names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|n| {
            let p = d.join(n);
            std::fs::write(&p, n.as_bytes()).unwrap();
            p
        })
        .collect()
}

#[test]
fn playlist_items_add_duplicate_reorder_remove() {
    let _g = isolated();
    let d = TestDir::new("pl_items");
    let list = files(&d, &["a.mp3", "b.mp3", "c.mp3"]);
    let folder = playlists::create(node("folder", "Sets", None)).unwrap();
    assert_eq!(folder["action"], "playlistNodeCreated");
    let pl = playlists::create(node("playlist", "Friday", Some(&id(&folder)))).unwrap();
    let pid = id(&pl);
    assert!(pl["nodes"].as_array().unwrap().len() >= 2);

    let added = playlists::add_tracks(&pid, &list).unwrap();
    assert_eq!(added["added"], 3, "{added}");
    let t = playlists::tracks(&pid).unwrap();
    assert_eq!(track_names(&t), ["a.mp3", "b.mp3", "c.mp3"], "{t}");

    let item_ids: Vec<String> = t["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["itemId"].as_str().unwrap().to_string())
        .collect();
    let dup = playlists::duplicate_items(&pid, &item_ids[..1]).unwrap();
    assert_eq!(dup["newItemIds"].as_array().unwrap().len(), 1);
    assert_eq!(track_names(&dup).len(), 4);

    let reversed: Vec<String> = item_ids.iter().rev().cloned().collect();
    let re = playlists::reorder_items(&pid, &reversed).unwrap();
    assert_eq!(re["action"], "playlistItemsReordered");
    assert_eq!(track_names(&re)[0], "c.mp3", "{re}");

    let rm = playlists::remove_items(&pid, &item_ids[1..2]).unwrap();
    assert_eq!(rm["removed"], 1);
    assert!(!track_names(&rm).contains(&"b.mp3".to_string()));

    // Deleting the folder (and its playlist) never touches the audio
    let del = playlists::delete(&id(&folder)).unwrap();
    assert_eq!(del["action"], "playlistNodeDeleted");
    assert!(list.iter().all(|f| f.exists()));
    assert!(playlists::tracks(&pid).is_err() || track_names(&playlists::tracks(&pid).unwrap()).is_empty());
}

#[test]
fn update_keeps_absent_fields_and_null_moves_to_the_top() {
    let _g = isolated();
    let folder = playlists::create(node("folder", "F", None)).unwrap();
    let pl = playlists::create(node("playlist", "P", Some(&id(&folder)))).unwrap();
    let pid = id(&pl);
    let rename: NodeUpdate = serde_json::from_value(json!({ "nodeId": pid, "name": "P2" })).unwrap();
    let r = playlists::update(rename).unwrap();
    assert_eq!(r["node"]["name"], "P2");
    assert_eq!(r["node"]["parentId"], json!(id(&folder)), "parent kept: {r}");
    let to_top: NodeUpdate = serde_json::from_value(json!({ "nodeId": pid, "parentId": null })).unwrap();
    let r = playlists::update(to_top).unwrap();
    assert!(r["node"]["parentId"].is_null(), "{r}");
    playlists::delete(&id(&folder)).unwrap();
    playlists::delete(&pid).unwrap();
}

#[test]
fn m3u_export_then_import() {
    let _g = isolated();
    let d = TestDir::new("pl_m3u");
    let list = files(&d, &["x.mp3", "y.mp3"]);
    let pl = playlists::create(node("playlist", "Export me", None)).unwrap();
    let pid = id(&pl);
    playlists::add_tracks(&pid, &list).unwrap();
    let m3u = d.join("out.m3u");
    let e = playlists::export_m3u(&pid, &m3u).unwrap();
    assert_eq!(e["count"], 2);
    let text = std::fs::read_to_string(&m3u).unwrap();
    assert!(text.contains("x.mp3") && text.contains("y.mp3"), "{text}");

    let imp = playlists::import_m3u(&m3u, None, Some("Imported".into())).unwrap();
    assert_eq!(imp["count"], 2, "{imp}");
    assert_eq!(imp["node"]["name"], "Imported");
    playlists::delete(&pid).unwrap();
    playlists::delete(&id(&imp)).unwrap();
}

#[test]
fn save_m3u_is_atomic() {
    let d = TestDir::new("pl_save");
    let app = TestApp::new();
    let dest = d.join("list.m3u8");
    let v = playlists::save_m3u(&app.ctx, &["/m/a.mp3".into()], &dest).unwrap();
    assert_eq!(v["action"], "notify");
    assert!(std::fs::read_to_string(&dest).unwrap().contains("a.mp3"));

    // The disk refuses the final rename: the old playlist stays whole, no temporary is left
    std::fs::write(&dest, b"old").unwrap();
    let failing = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(
        Op::Rename,
        1,
        ErrorKind::PermissionDenied,
    )));
    assert!(playlists::save_m3u(&failing.ctx, &["/m/b.mp3".into()], &dest).is_err());
    assert_eq!(std::fs::read(&dest).unwrap(), b"old");
    assert_eq!(list_names(d.path()), ["list.m3u8"]);
}
