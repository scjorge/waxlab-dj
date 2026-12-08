//! The renamer's template language: what a template turns a file's tags into. A wrong name is a
//! file the user can no longer find, so every variable, property and function is pinned here,
//! with the templates that are broken (bad numbers, unknown functions, missing parameters).
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use waxlab_renamer::ac::{Autocomplete, DocSymbolType};
use waxlab_renamer::docs::FullDocs;
use waxlab_renamer::{Renamer, RenamerConfig, TemplateParser};
use waxlab_tagger::{AudioFileFormat, AudioFileInfo, Field, FileTaggedStatus};

fn info(path: &Path, tags: &[(Field, &[&str])]) -> AudioFileInfo {
    let mut map = HashMap::new();
    for (field, values) in tags {
        map.insert(
            field.by_format(&AudioFileFormat::MP3).to_string(),
            values.iter().map(|v| v.to_string()).collect(),
        );
    }
    map.insert("TXXX:MOOD".to_string(), vec!["Happy".to_string()]);
    AudioFileInfo {
        title: None,
        artists: vec![],
        format: AudioFileFormat::MP3,
        path: path.to_path_buf(),
        isrc: None,
        duration: None,
        track_number: None,
        tagged: FileTaggedStatus::Untagged,
        tags: map,
    }
}

fn track() -> AudioFileInfo {
    info(
        Path::new("/music/Some Album/01 file.mp3"),
        &[
            (Field::Title, &["Strobe: Live?"]),
            (Field::Artist, &["deadmau5", "Kaskade", "Alpha"]),
            (Field::AlbumArtist, &["Various", "Others"]),
            (Field::Album, &["For Lack of a Better Name"]),
            (Field::Key, &["8A"]),
            (Field::BPM, &["128"]),
            (Field::TrackNumber, &["7"]),
            (Field::DiscNumber, &["2"]),
            (Field::Genre, &["house"]),
        ],
    )
}

/// Every (template, expected name) pair that renders differently
fn check(cases: &[(&str, &str)], info: &AudioFileInfo) {
    let failures: Vec<_> = cases
        .iter()
        .map(|(tpl, want)| (tpl, want, render(tpl, info)))
        .filter(|(_, want, got)| **want != *got)
        .map(|(tpl, want, got)| format!("{tpl}: {got:?}, expected {want:?}"))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn render(template: &str, info: &AudioFileInfo) -> String {
    let config = RenamerConfig::default_with_paths("", template);
    TemplateParser::parse(template).evaluate(info, &config)
}

#[test]
fn variables_and_properties() {
    let t = track();
    let cases = [
        // Characters no file name can hold are dropped
        ("%title%", "Strobe Live"),
        ("%artist%", "deadmau5, Kaskade, Alpha"),
        ("%artists%", "deadmau5"),
        ("%albumartist%", "Various, Others"),
        ("%albumartists%", "Various"),
        ("%ALBUM%", "For Lack of a Better Name"),
        ("%key% %bpm%", "8A 128"),
        ("%track%-%tracknumber%", "7-7"),
        ("%disc%%disk%%discnumber%%disknumber%", "2222"),
        ("%genre%", "house"),
        ("%TXXX:MOOD%", "Happy"),
        ("%filename%", "01 file"),
        ("%nothing%", ""),
        ("%artist.0%", "deadmau5"),
        ("%artist.1%", "Kaskade"),
        ("%artist.first%|%artist.last%", "deadmau5|Alpha"),
        ("%artist.9%", ""),
        ("%artist.middle%", ""),
        // Tags are lists, so even a single one has an index; a property of a plain text value
        // makes the whole command empty
        ("%title.0%", "Strobe Live"),
        ("%filename.0%", ""),
        ("%.title%", "Strobe Live"),
        // Text inside a command, around the value, is kept as typed
        ("%\"[\"key\"]\"%", "[8A]"),
        ("%\"a \\\"b\\\" \"title%", "a b Strobe Live"),
        // Constants outside commands are never sanitized: "/" makes folders
        ("%album%/%track%. %title%", "For Lack of a Better Name/7. Strobe Live"),
        ("no command", "no command"),
    ];
    check(&cases, &t);
    assert!(render("%path%", &t).ends_with("01 file.mp3"));
    assert_eq!(
        render("%abspath%", &t),
        "",
        "a file that isn't there has no absolute path"
    );
}

#[test]
fn every_function() {
    let t = track();
    let cases = [
        ("%title.lower()%", "strobe live"),
        ("%genre.lowercase().upper()%", "HOUSE"),
        ("%genre.uppercase()%", "HOUSE"),
        ("%genre.capitalize()%", "House"),
        ("%nothing.capitalize()%", ""),
        ("%album.titlecase()%", "For Lack of a Better Name"),
        // Text values (the file name) slice by character, tags (lists) by item
        ("%filename.slice(1, 3)%", "1 "),
        ("%filename.range(3)%", "file"),
        ("%filename.slice(5, 1)%", "le"),
        ("%genre.slice(1, 3)%", ""),
        ("%artist.slice(1)%", "Kaskade, Alpha"),
        ("%artist.slice(0, 2)%", "deadmau5, Kaskade"),
        ("%artist.slice(1, 99)%", "Kaskade, Alpha"),
        ("%artist.slice(2, 1)%", ""),
        ("%artist.slice(9)%", ""),
        // A backslash for the regex is written twice
        ("%album.replace(\"\\\\s+\", \"_\")%", "For_Lack_of_a_Better_Name"),
        ("%album.replace(\" \", \"-\")%", "For-Lack-of-a-Better-Name"),
        ("%genre.pad(\" \", 7)%", "  house"),
        ("%genre.replace(\"(\", \"x\")%", ""),
        ("%track.pad(\"0\", 3)%", "007"),
        ("%track.pad(\"0\", 0)%", "7"),
        ("%artist.sort()%", "Alpha, deadmau5, Kaskade"),
        ("%genre.sort()%", "house"),
        ("%filename.reverse()%", "elif 10"),
        ("%genre.reverse()%", "house"),
        ("%artist.reverse()%", "Alpha, Kaskade, deadmau5"),
        ("%artist.join(\" & \")%", "deadmau5 & Kaskade & Alpha"),
        ("%artist.join(\", \")%", "deadmau5, Kaskade, Alpha"),
        ("%genre.join(\"+\")%", "house"),
        ("%artist.parent()%", "deadmau5, Kaskade"),
        ("%genre.parent()%", ""),
        ("%albumartists.parent()%", ""),
        ("%artist.filename()%", "Alpha"),
        ("%genre.filename()%", "house"),
        ("%key.uncamelot()%", "Am"),
        ("%key.uncamelot().camelot()%", "8A"),
        ("%artist.camelot()%", "deadmau5, Kaskade, Alpha"),
        ("%artist.uncamelot()%", "deadmau5, Kaskade, Alpha"),
        // Broken templates give an empty value, never a crash
        ("%genre.nosuch()%", ""),
        ("%genre.slice()%", ""),
        ("%genre.slice(\"a\")%", ""),
        ("%genre.slice(1x)%", ""),
        ("%genre.pad(1, 2)%", ""),
        ("%genre.replace(\"a\")%", ""),
        ("%nothing.lower()%", ""),
    ];
    check(&cases, &t);
    // Paths: parent and file name of a path value
    let p = info(Path::new("/a/b/c.mp3"), &[]);
    assert_eq!(render("%path.parent().filename()%", &p), "b");
    assert_eq!(render("%path.filename()%", &p), "c.mp3");
}

/// Year, month and day are read from the file itself
#[test]
fn the_date_comes_from_the_file() {
    let dir = std::env::temp_dir().join(format!("wl_renamer_date_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("t.mp3");
    let mut bytes = vec![0xff, 0xfb, 0x90, 0x00];
    bytes.resize(417, 0);
    std::fs::write(&p, bytes).unwrap();
    let mut tag = waxlab_tag::Tag::load_file(&p, true).unwrap();
    tag.tag_mut().set_date(
        &waxlab_tag::TagDate {
            year: 2004,
            month: Some(5),
            day: None,
        },
        true,
    );
    tag.tag_mut().save_file(&p).unwrap();
    let i = info(&p, &[]);
    assert_eq!(render("%year%-%month%", &i), "2004-5");
    assert_eq!(render("%day%", &i), "", "no day in the date");
    assert!(render("%abspath%", &i).ends_with("t.mp3"));
    assert_eq!(render("%year%", &info(&dir.join("gone.mp3"), &[])), "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn names_and_folders_from_a_template() {
    let dir = std::env::temp_dir().join(format!("wl_renamer_gen_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Sub")).unwrap();
    let a = dir.join("a.mp3");
    let b = dir.join("Sub/b.mp3");
    std::fs::write(&a, b"a").unwrap();
    std::fs::write(&b, b"b").unwrap();
    let tagged = |p: &Path, title: &'static str| info(p, &[(Field::Title, &[title]), (Field::Album, &["LP"])]);

    let mut config = RenamerConfig::default_with_paths(&dir, "%album%/%title%");
    let mut r = Renamer::new(TemplateParser::parse(&config.template));
    let files = || {
        vec![
            Ok(tagged(&a, "One")),
            Err(anyhow::anyhow!("unreadable")),
            Ok(tagged(&b, "Two")),
        ]
    };
    let out = r.generate(files(), &config).unwrap();
    assert_eq!(out.len(), 2, "an unreadable file is left out");
    assert_eq!(out[0], (a.clone(), dir.join("LP/One.mp3")));
    assert_eq!(out[1], (b.clone(), dir.join("LP/Two.mp3")));

    // Keeping subfolders, into another folder
    config.keep_subfolders = true;
    config.out_dir = Some(dir.join("out"));
    let out = r.generate(files(), &config).unwrap();
    assert_eq!(out[1].1, dir.join("out/Sub/LP/Two.mp3"));

    // A playlist file as input: each file is renamed in its own folder
    let list = dir.join("list.m3u");
    std::fs::write(&list, b"").unwrap();
    let in_place = RenamerConfig {
        path: list,
        keep_subfolders: false,
        ..config.clone()
    };
    let in_place = RenamerConfig {
        out_dir: Some(PathBuf::from(" ")),
        ..in_place
    };
    let out = r.generate(files(), &in_place).unwrap();
    assert_eq!(out[1].1, dir.join("Sub/LP/Two.mp3"));

    let empty = RenamerConfig::default_with_paths(&dir, " ");
    assert!(r.generate(files(), &empty).is_err(), "no template");
    let missing = RenamerConfig::default_with_paths(dir.join("nope"), "%title%");
    assert!(r.generate(files(), &missing).is_err(), "no such folder");

    // A trailing "/" gives no file name, so the rename refuses it; reserved names are made safe
    let mut slash = Renamer::new(TemplateParser::parse("%album%/"));
    assert_eq!(
        slash.generate_name(&dir, &tagged(&a, "x"), &config),
        dir.join("LP/.mp3")
    );
    let mut reserved = Renamer::new(TemplateParser::parse("%title%"));
    let name = reserved.generate_name(&dir, &tagged(&a, "CON"), &config);
    assert_ne!(name, dir.join("CON.mp3"), "a name Windows refuses");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn syntax_highlighting_marks_every_part() {
    let tpl = "%artist.first.slice(0, 3)% - %\"x\"title.replace(\"a\", \"b\")%";
    let html = Renamer::new(TemplateParser::parse(tpl)).generate_html(tpl);
    for class in [
        "syntax_text",
        "syntax_string",
        "syntax_number",
        "syntax_function",
        "syntax_operator",
        "syntax_property",
        "syntax_variable",
    ] {
        assert!(
            html.contains(&format!("__renamer_{class}")),
            "{class} missing in {html}"
        );
    }
    assert!(html.contains("&nbsp;-&nbsp;"));
}

#[test]
fn autocomplete_suggests_by_position() {
    let names = |input: &str| -> Vec<String> {
        Autocomplete::parse(input)
            .suggest()
            .into_iter()
            .map(|s| s.name)
            .collect()
    };
    assert!(names("%ti").contains(&"title".to_string()));
    assert_eq!(Autocomplete::parse("%ti").suggestion_offset(), 2);
    // After one dot: properties first, then functions
    let after_dot = Autocomplete::parse("%artist.").suggest();
    assert!(after_dot.len() <= 5 && !after_dot.is_empty());
    assert_eq!(after_dot[0].kind, DocSymbolType::Property);
    assert!(names("%artist.fi").contains(&"first".to_string()));
    // After two dots: functions only
    let funcs = Autocomplete::parse("%artist.first.lo").suggest();
    assert!(funcs.iter().all(|s| s.kind == DocSymbolType::Function));
    assert!(funcs.iter().any(|s| s.name == "lower"));
    assert!(names("%artist.first.lower().").iter().all(|n| !n.is_empty()));
    // Nothing outside a command, inside a string or inside the parameters
    for input in ["plain", "%title%", "%\"str", "%artist.slice(", "%artist.\\\"x"] {
        assert!(
            names(input).is_empty() || input.ends_with('x'),
            "{input}: {:?}",
            names(input)
        );
    }
    let html = Autocomplete::parse("%ti").suggest_html();
    assert!(html.iter().all(|s| s.doc.starts_with('<')), "markdown turned into HTML");

    let docs = FullDocs::get();
    assert!(!docs.variables.is_empty() && !docs.properties.is_empty() && !docs.functions.is_empty());
    let html = docs.html();
    assert!(html.functions.iter().all(|f| f.doc.contains("<p>")));
}
