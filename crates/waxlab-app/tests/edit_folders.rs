//! Edit project folders (spec `docs/specs/edit-project-folders.md`): kept in
//! `edit_projects/folders.json` next to the projects, written atomically, cleaned up when
//! projects go away, migrated once from the webview's `localStorage`. Bug they prevent: on macOS
//! the folders lived only in WebKit's storage, so a cleared data folder still showed them.

use serde_json::{json, Value};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;
use waxlab_app::edit::{LegacyFolders, Projects};
use waxlab_app::testing::TestApp;
use waxlab_fs::{FaultFs, Op, RealFs};
use waxlab_test_support::{list_names, TestDir};

fn new_project(projects: &Projects, name: &str) -> String {
    projects.create(name, false).unwrap()["project"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn folders(list: &Value) -> Vec<(String, String)> {
    list["folders"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| {
            (
                f["id"].as_str().unwrap().to_string(),
                f["name"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn folder_names(list: &Value) -> Vec<String> {
    folders(list).into_iter().map(|(_, n)| n).collect()
}

fn folder_of(list: &Value, project: &str) -> Option<String> {
    list["projects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == project)
        .and_then(|p| p["folderId"].as_str().map(str::to_string))
}

fn file(root: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(root.join("folders.json")).unwrap()).unwrap()
}

fn legacy(v: Value) -> LegacyFolders {
    serde_json::from_value(v).unwrap()
}

#[test]
fn folders_are_created_renamed_deleted_and_hold_projects() {
    let d = TestDir::new("edit_folders_crud");
    let root = d.join("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    let a = new_project(&projects, "A");
    let b = new_project(&projects, "B");

    let list = projects.folder_create("  Sets  ").unwrap();
    assert_eq!(list["action"], "editProjectsList");
    let (sets, _) = folders(&list)[0].clone();
    assert_eq!(folder_names(&list), ["Sets"]);
    // A blank name creates nothing; a long one is cut at 100 characters
    assert_eq!(folder_names(&projects.folder_create("   ").unwrap()), ["Sets"]);
    let long = projects.folder_create(&"é".repeat(150)).unwrap();
    assert_eq!(folder_names(&long)[1].chars().count(), 100);

    let list = projects.move_to_folder(&a, Some(&sets)).unwrap();
    assert_eq!(folder_of(&list, &a), Some(sets.clone()));
    assert_eq!(folder_of(&list, &b), None);
    assert_eq!(file(&root)["projects"][&a], json!(sets));
    assert_eq!(file(&root)["version"], 1);

    let list = projects.folder_rename(&sets, "Gigs").unwrap();
    assert_eq!(folder_names(&list)[0], "Gigs");
    // A blank name renames nothing
    assert_eq!(folder_names(&projects.folder_rename(&sets, " ").unwrap())[0], "Gigs");

    // Out of the folder, and back in
    assert_eq!(folder_of(&projects.move_to_folder(&a, None).unwrap(), &a), None);
    projects.move_to_folder(&a, Some(&sets)).unwrap();

    // Deleting the folder keeps its project, now without a folder
    let list = projects.folder_delete(&sets).unwrap();
    assert!(!folder_names(&list).contains(&"Gigs".to_string()));
    assert_eq!(list["projects"].as_array().unwrap().len(), 2);
    assert_eq!(folder_of(&list, &a), None);
    assert!(file(&root)["projects"].as_object().unwrap().is_empty());
}

#[test]
fn a_project_gone_leaves_the_map_and_the_index_is_not_where_folders_live() {
    let d = TestDir::new("edit_folders_prune");
    let root = d.join("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    let a = new_project(&projects, "A");
    let b = new_project(&projects, "B");
    let id = folders(&projects.folder_create("Sets").unwrap())[0].0.clone();
    projects.move_to_folder(&a, Some(&id)).unwrap();
    projects.move_to_folder(&b, Some(&id)).unwrap();

    // Deleted in the app: out of the map
    projects.delete(&a).unwrap();
    assert!(file(&root)["projects"].get(&a).is_none());
    // Deleted by hand: out of the map at the next list
    fs::remove_dir_all(root.join(&b)).unwrap();
    projects.list().unwrap();
    assert!(file(&root)["projects"].as_object().unwrap().is_empty());

    // The index is a cache: deleting it keeps the folders
    let c = new_project(&projects, "C");
    projects.move_to_folder(&c, Some(&id)).unwrap();
    for name in list_names(&root).into_iter().filter(|n| n.starts_with("index.db")) {
        fs::remove_file(root.join(name)).unwrap();
    }
    let list = projects.list().unwrap();
    assert_eq!(folder_names(&list), ["Sets"]);
    assert_eq!(folder_of(&list, &c), Some(id));
}

#[test]
fn unknown_or_unsafe_ids_change_nothing() {
    let d = TestDir::new("edit_folders_ids");
    let root = d.join("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    let a = new_project(&projects, "A");
    let id = folders(&projects.folder_create("Sets").unwrap())[0].0.clone();
    projects.move_to_folder(&a, Some(&id)).unwrap();
    let before = fs::read(root.join("folders.json")).unwrap();

    assert_eq!(folder_names(&projects.folder_rename("nope", "X").unwrap()), ["Sets"]);
    projects.folder_delete("nope").unwrap();
    projects.move_to_folder(&a, Some("nope")).unwrap();
    projects.move_to_folder("missing_project", Some(&id)).unwrap();
    for bad in ["..", "../x", "a/b", "C:\\x", ""] {
        projects.move_to_folder(bad, Some(&id)).unwrap();
    }
    assert_eq!(fs::read(root.join("folders.json")).unwrap(), before);
    assert_eq!(folder_of(&projects.list().unwrap(), &a), Some(id));
    // A project copied in by hand has no folder
    fs::create_dir(root.join("byhand")).unwrap();
    fs::write(
        root.join("byhand/project.json"),
        r#"{"id":"byhand","name":"By hand","tracks":[],"clips":[]}"#,
    )
    .unwrap();
    assert_eq!(folder_of(&projects.list().unwrap(), "byhand"), None);
}

#[test]
fn the_old_local_storage_is_imported_once_and_only_where_projects_exist() {
    let d = TestDir::new("edit_folders_legacy");
    let root = d.join("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    let old = |project: &str| {
        legacy(json!({
            "folders": [{ "id": "fld_1", "name": "Old" }, { "id": "fld_2", "name": "Empty" }],
            "projects": { project: "fld_1", "deleted_long_ago": "fld_1", "x": "fld_unknown" }
        }))
    };

    // A fresh data folder (the reported case): nothing comes back
    let list = projects.import_legacy_folders(old("none")).unwrap();
    assert!(folder_names(&list).is_empty());
    assert!(!root.join("folders.json").exists());

    // An existing install: the folders come over, entries of missing projects do not
    let a = new_project(&projects, "A");
    let list = projects.import_legacy_folders(old(&a)).unwrap();
    assert_eq!(folder_names(&list), ["Old", "Empty"]);
    assert_eq!(folder_of(&list, &a).as_deref(), Some("fld_1"));
    assert_eq!(file(&root)["projects"].as_object().unwrap().len(), 1);

    // Once folders.json exists, a second import changes nothing
    projects.folder_rename("fld_1", "Renamed").unwrap();
    let list = projects
        .import_legacy_folders(legacy(
            json!({ "folders": [{ "id": "z", "name": "Z" }], "projects": {} }),
        ))
        .unwrap();
    assert_eq!(folder_names(&list), ["Renamed", "Empty"]);
}

#[test]
fn a_failed_save_keeps_the_old_file_and_says_why() {
    let d = TestDir::new("edit_folders_fault");
    let root = d.join("edit_projects");
    let app = TestApp::new();
    let projects = Projects::at(&app.ctx, root.clone()).unwrap();
    let a = new_project(&projects, "A");
    projects.folder_create("Sets").unwrap();
    let before = fs::read(root.join("folders.json")).unwrap();

    // Disk full when the temporary is written, then when it is renamed over the file
    for (op, kind) in [
        (Op::WriteNew, ErrorKind::StorageFull),
        (Op::Rename, ErrorKind::PermissionDenied),
    ] {
        let failing = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).fail_on(op, 1, kind)));
        let projects = Projects::at(&failing.ctx, root.clone()).unwrap();
        let err = projects.folder_create("New").unwrap_err();
        let code = waxlab_app::errors::describe_anyhow(&err).map(|c| c.code);
        assert!(code.is_some(), "{op:?}: a translated error, got {err:#}");
        assert_eq!(fs::read(root.join("folders.json")).unwrap(), before, "{op:?}");
        assert_eq!(
            list_names(&root).iter().filter(|n| n.starts_with('.')).count(),
            0,
            "{op:?}"
        );
    }

    // Power loss after each step: the old file or the new one, complete
    for n in 0..4 {
        let crashing = TestApp::with_fs(Arc::new(FaultFs::new(RealFs).crash_after(n)));
        let p = Projects::at(&crashing.ctx, root.clone()).unwrap();
        let _ = p.move_to_folder(&a, Some("missing"));
        let _ = p.folder_create(&format!("Crash {n}"));
        let now = file(&root);
        assert!(now["folders"].is_array(), "after {n} steps: {now}");
    }
    // A temporary a crash left behind is cleaned up by the next list
    projects.list().unwrap();
    assert_eq!(list_names(&root).iter().filter(|n| n.starts_with('.')).count(), 0);
}

#[test]
fn a_corrupt_or_newer_file_is_kept_aside_never_overwritten() {
    for (case, content) in [
        ("corrupt", "{ not json".to_string()),
        (
            "newer",
            json!({ "version": 99, "folders": [], "projects": {} }).to_string(),
        ),
    ] {
        let d = TestDir::new(&format!("edit_folders_{case}"));
        let root = d.join("edit_projects");
        let app = TestApp::new();
        let projects = Projects::at(&app.ctx, root.clone()).unwrap();
        new_project(&projects, "A");
        fs::write(root.join("folders.json"), &content).unwrap();

        let list = projects.list().unwrap();
        assert!(folder_names(&list).is_empty(), "{case}");
        let backups: Vec<String> = list_names(&root)
            .into_iter()
            .filter(|n| n.starts_with("folders.json.bak-"))
            .collect();
        assert_eq!(backups.len(), 1, "{case}: {:?}", list_names(&root));
        assert_eq!(fs::read_to_string(root.join(&backups[0])).unwrap(), content, "{case}");

        // The next action starts a new file
        assert_eq!(
            folder_names(&projects.folder_create("Fresh").unwrap()),
            ["Fresh"],
            "{case}"
        );
        assert_eq!(fs::read_to_string(root.join(&backups[0])).unwrap(), content, "{case}");
    }
}
