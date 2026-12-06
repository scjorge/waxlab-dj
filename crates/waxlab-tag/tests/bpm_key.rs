//! BPM and key read the same way everywhere (the library scan and the Tag view disagreed: the
//! Library dashboard said "no BPM" for tracks the Tag view showed with one).
use waxlab_tag::id3::ID3Tag;
use waxlab_tag::{read_bpm, read_key, Field, TagImpl};

fn tag() -> ID3Tag {
    ID3Tag::load_or_new("/nonexistent/bpm_key.mp3")
}

#[test]
fn bpm_with_a_decimal_comma_or_point() {
    for (raw, want) in [("128", 128.0), ("89.5", 89.5), ("89,5", 89.5), (" 124 ", 124.0)] {
        let mut t = tag();
        t.set_field(Field::BPM, vec![raw.into()], true);
        assert_eq!(read_bpm(&t), Some(want), "{raw:?}");
    }
}

#[test]
fn bpm_falls_back_to_the_custom_frames_dj_apps_write() {
    let mut t = tag();
    t.set_raw("TEMPO", vec!["126,00".into()], true);
    assert_eq!(read_bpm(&t), Some(126.0));
}

#[test]
fn no_bpm_for_zero_text_or_infinity() {
    for raw in ["0", "-3", "fast", "inf", "NaN", ""] {
        let mut t = tag();
        t.set_field(Field::BPM, vec![raw.into()], true);
        assert_eq!(read_bpm(&t), None, "{raw:?}");
    }
}

#[test]
fn key_falls_back_to_initialkey() {
    let mut t = tag();
    assert_eq!(read_key(&t), None);
    t.set_raw("INITIALKEY", vec![" 8A\0".into()], true);
    assert_eq!(read_key(&t).as_deref(), Some("8A"));
    t.set_field(Field::Key, vec!["Am".into()], true);
    assert_eq!(read_key(&t).as_deref(), Some("Am"));
}
