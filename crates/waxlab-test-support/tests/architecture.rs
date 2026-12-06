//! Architecture guard: the crates depend on each other only inward, as CLAUDE.md
//! ("Architecture") describes. A new crate must be given a layer here, and a dependency that
//! points outward (a lower layer using a higher one) fails this test on every OS.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Layer of each crate: a crate may depend only on crates of the same or a lower layer.
const LAYERS: &[(&str, u8)] = &[
    // 0: the only place that changes the disk; depends on no other crate
    ("waxlab-fs", 0),
    // 1: base and media: formats, processes, settings, http
    ("waxlab-media", 1),
    ("waxlab-shared", 1),
    // 2: domain and adapters
    ("waxlab-tag", 2),
    ("waxlab-tagger", 2),
    ("waxlab-renamer", 2),
    ("waxlab-loudness", 2),
    ("waxlab-player", 2),
    ("waxlab-playlist", 2),
    ("waxlab-platforms", 2),
    ("waxlab-stream", 2),
    ("waxlab-transfer", 2),
    // exporting and syncing to other apps (ADR 003)
    ("waxlab-export", 2),
    // background worker processes: lock, local IPC, detached spawn (ADR 002)
    ("waxlab-worker", 2),
    ("waxlab-autotag", 2),
    // 3: application: the use cases
    ("waxlab-app", 3),
    // 4: interface: server, handlers and binaries
    ("waxlab-ui", 4),
    ("waxlab-dj", 4),
    ("waxlab-dj-cli", 4),
];

/// Test helpers: only ever a dev-dependency
const TEST_ONLY: &str = "waxlab-test-support";

/// External crates that belong to one layer only: (crate, the crates allowed to use it)
const RESTRICTED: &[(&str, &[&str])] = &[
    // the web server is the interface layer's business
    ("axum", &["waxlab-ui"]),
    // the async runtime stays out of the base and the pure domain
    (
        "tokio",
        &[
            "waxlab-app",
            "waxlab-transfer",
            "waxlab-worker",
            "waxlab-ui",
            "waxlab-dj-cli",
        ],
    ),
];

struct Manifest {
    name: String,
    /// Normal and build dependencies, all targets
    deps: Vec<String>,
}

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn table_keys(v: Option<&toml::Value>) -> Vec<String> {
    v.and_then(|t| t.as_table())
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default()
}

fn manifests() -> Vec<Manifest> {
    let mut out = vec![];
    let mut dirs: Vec<_> = std::fs::read_dir(crates_dir())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    dirs.sort();
    for dir in dirs {
        let path = dir.join("Cargo.toml");
        if !path.exists() {
            continue;
        }
        let doc: toml::Value = std::fs::read_to_string(&path).unwrap().parse().unwrap();
        let name = doc["package"]["name"].as_str().unwrap().to_string();
        let mut deps = table_keys(doc.get("dependencies"));
        deps.extend(table_keys(doc.get("build-dependencies")));
        if let Some(targets) = doc.get("target").and_then(|t| t.as_table()) {
            for t in targets.values() {
                deps.extend(table_keys(t.get("dependencies")));
                deps.extend(table_keys(t.get("build-dependencies")));
            }
        }
        out.push(Manifest { name, deps });
    }
    out
}

#[test]
fn crates_depend_only_inward() {
    let layers: BTreeMap<&str, u8> = LAYERS.iter().copied().collect();
    let mut errors = vec![];
    for m in manifests() {
        if m.name == TEST_ONLY {
            continue;
        }
        let Some(&own) = layers.get(m.name.as_str()) else {
            errors.push(format!("{} has no layer in LAYERS (tests/architecture.rs)", m.name));
            continue;
        };
        for d in &m.deps {
            if d == TEST_ONLY {
                errors.push(format!(
                    "{} uses {TEST_ONLY} as a normal dependency (dev-dependency only)",
                    m.name
                ));
            } else if let Some(&dep) = layers.get(d.as_str()) {
                if dep > own {
                    errors.push(format!(
                        "{} (layer {own}) depends on {d} (layer {dep}): dependencies point inward only",
                        m.name
                    ));
                }
            }
        }
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}

#[test]
fn restricted_external_crates_stay_in_their_layer() {
    let mut errors = vec![];
    for m in manifests() {
        for (ext, allowed) in RESTRICTED {
            if m.deps.iter().any(|d| d == ext) && !allowed.contains(&m.name.as_str()) {
                errors.push(format!("{} depends on {ext}, allowed only in {allowed:?}", m.name));
            }
        }
    }
    assert!(errors.is_empty(), "\n{}\n", errors.join("\n"));
}

#[test]
fn every_layer_is_known() {
    // Every crate listed in LAYERS exists, so the table cannot rot after a rename
    let names: Vec<String> = manifests().into_iter().map(|m| m.name).collect();
    for (name, _) in LAYERS {
        assert!(
            names.iter().any(|n| n == name),
            "{name} is in LAYERS but not in crates/"
        );
    }
}
