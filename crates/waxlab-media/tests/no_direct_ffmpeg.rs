//! Task 2.7: clippy blocks `Command::new` outside waxlab-media, but `waxlab_media::command` is
//! public for OS tools (open a folder, caffeinate...). This scan makes sure nobody uses it to run
//! ffmpeg directly: ffmpeg goes through `Transcoder`, `capture` or `stream`.

use std::path::Path;

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn ffmpeg_is_only_spawned_inside_waxlab_media() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let forbidden = [
        "command(ffmpeg",
        "command(&ffmpeg",
        "command(ff)",
        "command(&ff)",
        "find_bin(\"ffmpeg\")",
    ];
    let mut offenders = vec![];
    for krate in std::fs::read_dir(crates).unwrap().flatten() {
        let name = krate.file_name().to_string_lossy().to_string();
        let src = krate.path().join("src");
        if name == "waxlab-media" || !src.is_dir() {
            continue;
        }
        let mut files = vec![];
        rust_files(&src, &mut files);
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            // Unit tests at the end of a file may build fixtures however they like
            let code = text.split("#[cfg(test)]").next().unwrap_or("");
            for (i, line) in code.lines().enumerate() {
                if forbidden.iter().any(|p| line.contains(p)) {
                    offenders.push(format!("{}:{}: {}", f.display(), i + 1, line.trim()));
                }
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "ffmpeg spawned outside waxlab-media:\n{}",
        offenders.join("\n")
    );
}
