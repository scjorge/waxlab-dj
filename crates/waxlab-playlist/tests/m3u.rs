//! Reading M3U playlists written by other apps.
use std::path::PathBuf;
use waxlab_playlist::{get_files_from_m3u, get_files_from_playlist_file};

fn list_file(name: &str, bytes: &[u8]) -> (PathBuf, PathBuf) {
    let d = std::env::temp_dir().join(format!("wl_m3u_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(name);
    std::fs::write(&p, bytes).unwrap();
    (d, p)
}

/// A .m3u saved on Windows in Windows-1252 ("Canção.mp3") failed whole: "invalid utf-8"
#[test]
fn a_windows_1252_playlist_reads_with_its_accents() {
    let (d, p) = list_file(
        "latin.m3u",
        b"#EXTM3U\r\n#EXTINF:200,Artista - Can\xe7\xe3o\r\nCan\xe7\xe3o.mp3\r\n",
    );
    let files = get_files_from_playlist_file(&p).unwrap();
    assert_eq!(files, vec![d.join("Canção.mp3")]);
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn utf8_and_utf16_playlists_read_too() {
    let (d, p) = list_file("utf8.m3u8", "\u{feff}#EXTM3U\nCanção.mp3\n".as_bytes());
    assert_eq!(get_files_from_playlist_file(&p).unwrap(), vec![d.join("Canção.mp3")]);
    std::fs::remove_dir_all(&d).unwrap();

    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("#EXTM3U\r\nCanção.mp3\r\n".encode_utf16().flat_map(u16::to_le_bytes));
    let (d, p) = list_file("utf16.m3u", &utf16);
    assert_eq!(get_files_from_playlist_file(&p).unwrap(), vec![d.join("Canção.mp3")]);
    std::fs::remove_dir_all(&d).unwrap();
}

/// A BOM before a first line that is a path (no #EXTM3U) lost that track
#[test]
fn a_bom_before_the_first_path_is_dropped() {
    assert_eq!(
        get_files_from_m3u("\u{feff}/music/a.mp3\n", None),
        vec![PathBuf::from("/music/a.mp3")]
    );
}

/// `file://` lines (VLC, Rhythmbox, foobar2000) became `<playlist folder>/file:///…`
#[test]
fn file_uris_become_paths() {
    let files = get_files_from_m3u(
        "#EXTM3U\nfile:///music/a%20b.mp3\nfile://localhost/music/c.mp3\nfile:///C:/Music/d.mp3\n",
        Some(PathBuf::from("/lists")),
    );
    assert_eq!(
        files,
        vec![
            PathBuf::from("/music/a b.mp3"),
            PathBuf::from("/music/c.mp3"),
            PathBuf::from("C:/Music/d.mp3")
        ]
    );
}

#[test]
fn relative_and_absolute_paths_still_work() {
    let files = get_files_from_m3u(
        "#EXTM3U\r\nsub/a.mp3\r\n\r\n/abs/b.mp3\r\nhttp://radio/x\r\n",
        Some(PathBuf::from("/lists")),
    );
    assert_eq!(
        files,
        vec![PathBuf::from("/lists/sub/a.mp3"), PathBuf::from("/abs/b.mp3")]
    );
}
