#![allow(dead_code)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn tmp() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("wlfs_").tempdir().unwrap()
}

pub fn write(p: &Path, content: &str) -> PathBuf {
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(p, content).unwrap();
    p.to_path_buf()
}

pub fn read(p: &Path) -> String {
    fs::read_to_string(p).unwrap_or_else(|e| panic!("reading {p:?}: {e}"))
}

/// Every regular file under `root` (relative path → content); temporaries listed separately
pub fn snapshot(root: &Path) -> (BTreeMap<String, String>, Vec<String>) {
    let mut files = BTreeMap::new();
    let mut temps = vec![];
    fn walk(base: &Path, dir: &Path, files: &mut BTreeMap<String, String>, temps: &mut Vec<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let rel = p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
            let name = e.file_name().to_string_lossy().to_string();
            let ft = fs::symlink_metadata(&p).unwrap().file_type();
            if waxlab_fs::is_temp_name(&name) {
                temps.push(rel);
            } else if ft.is_dir() {
                walk(base, &p, files, temps);
            } else if ft.is_file() {
                files.insert(rel, fs::read_to_string(&p).unwrap_or_else(|_| "<binary>".into()));
            } else {
                files.insert(rel, format!("<link {}>", fs::read_link(&p).unwrap().display()));
            }
        }
    }
    walk(root, root, &mut files, &mut temps);
    (files, temps)
}

/// True when the temp volume ignores letter case (macOS/Windows defaults)
pub fn case_insensitive(dir: &Path) -> bool {
    let probe = write(&dir.join("case_probe"), "x");
    let insensitive = dir.join("CASE_PROBE").exists();
    fs::remove_file(probe).unwrap();
    insensitive
}

/// Small deterministic generator (no external crates offline) for property-style tests
pub struct Lcg(pub u64);

impl Lcg {
    pub fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A random tree of folders and files under `root`; returns the number of files
pub fn random_tree(root: &Path, rng: &mut Lcg, depth: u32) -> usize {
    fs::create_dir_all(root).unwrap();
    let mut count = 0;
    for i in 0..(1 + rng.below(4)) {
        let content: String = (0..rng.below(200))
            .map(|_| (b'a' + rng.below(26) as u8) as char)
            .collect();
        write(
            &root.join(format!("f{i} ç.{}", ["mp3", "flac", "txt"][rng.below(3) as usize])),
            &content,
        );
        count += 1;
    }
    if depth > 0 {
        for i in 0..rng.below(3) {
            count += random_tree(&root.join(format!("d{i}")), rng, depth - 1);
        }
    }
    count
}

/// Every entry name directly inside `dir`
pub fn all_names(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    v.sort();
    v
}
