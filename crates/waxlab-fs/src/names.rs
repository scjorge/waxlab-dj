//! Valid file names on every OS (task 1.11, R-006): one rule set for the renamer, transfers to
//! FAT/exFAT drives and downloads.

/// Make `name` a single valid path component on Windows, macOS and Linux (and FAT/exFAT):
/// - `< > : " / \ | ? *` become `_`; control characters are dropped;
/// - trailing dots and spaces are removed (Windows silently strips them, making files unreachable);
/// - Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, with
///   or without extension) get a `_` prefix;
/// - longer than 255 bytes: shortened at a character boundary, keeping the extension;
/// - nothing left: `fallback`.
pub fn sanitize_component(name: &str, fallback: &str) -> String {
    let mut out: String = name
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c => c,
        })
        .collect();
    out.truncate(out.trim_end_matches([' ', '.']).len());
    if out.is_empty() {
        return fallback.to_string();
    }
    if is_reserved(&out) {
        out.insert(0, '_');
    }
    shorten(out, 255)
}

fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end().to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit()
            && stem.as_bytes()[3] != b'0')
}

fn shorten(name: String, max: usize) -> String {
    if name.len() <= max {
        return name;
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 && name.len() - i <= 16 => (&name[..i], &name[i..]),
        _ => (name.as_str(), ""),
    };
    let mut cut = max.saturating_sub(ext.len()).min(stem.len());
    while !stem.is_char_boundary(cut) {
        cut -= 1;
    }
    let stem = stem[..cut].trim_end_matches([' ', '.']);
    format!("{stem}{ext}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_cases() {
        assert_eq!(sanitize_component("Track: 01? *mix*.", "_"), "Track_ 01_ _mix_");
        assert_eq!(sanitize_component("...", "_"), "_");
        assert_eq!(sanitize_component("a\tb\nc.mp3", "_"), "abc.mp3");
        assert_eq!(sanitize_component("CON", "_"), "_CON");
        assert_eq!(sanitize_component("nul.mp3", "_"), "_nul.mp3");
        assert_eq!(sanitize_component("COM1.flac", "_"), "_COM1.flac");
        assert_eq!(sanitize_component("COM0.flac", "_"), "COM0.flac");
        assert_eq!(sanitize_component("Console.mp3", "_"), "Console.mp3");
        assert_eq!(sanitize_component("Ação é ü.mp3", "_"), "Ação é ü.mp3");
    }

    #[test]
    fn long_names_keep_extension_and_char_boundaries() {
        let long = format!("{}.flac", "ç".repeat(200)); // 400 bytes + ext
        let s = sanitize_component(&long, "_");
        assert!(s.len() <= 255, "{}", s.len());
        assert!(s.ends_with(".flac"));
    }

    /// Property: whatever the input, the result is a valid component everywhere
    #[test]
    fn property_result_is_always_valid() {
        let alphabet: Vec<char> = "aZ09 ._-:/\\|?*\"<>\t\n\u{0}çé漢🎵CONulptm".chars().collect();
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        for _ in 0..5000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let len = (seed >> 58) as usize;
            let mut name = String::new();
            for i in 0..len * 5 {
                let k = ((seed >> (i % 50)) as usize + i * 7) % alphabet.len();
                name.push(alphabet[k]);
            }
            let s = sanitize_component(&name, "_");
            assert!(!s.is_empty());
            assert!(s.len() <= 255);
            assert!(!s.chars().any(|c| c.is_control() || "<>:\"/\\|?*".contains(c)), "{s:?}");
            assert!(!s.ends_with(' ') && !s.ends_with('.'), "{s:?}");
            assert!(!is_reserved(&s), "{s:?}");
            assert_eq!(sanitize_component(&s, "_"), s, "idempotent: {s:?}");
        }
    }
}
