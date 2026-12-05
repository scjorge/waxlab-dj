//! Musical keys in every common notation: Camelot, Open Key and standard.

/// Standard name of each Camelot key (the first one is what `from_camelot` writes)
pub const CAMELOT_NOTES: [(&str, &str); 34] = [
    ("Abm", "1A"),
    ("G#m", "1A"),
    ("B", "1B"),
    ("D#m", "2A"),
    ("Ebm", "2A"),
    ("Gb", "2B"),
    ("F#", "2B"),
    ("A#m", "3A"),
    ("Bbm", "3A"),
    ("C#", "3B"),
    ("Db", "3B"),
    ("Fm", "4A"),
    ("G#", "4B"),
    ("Ab", "4B"),
    ("Cm", "5A"),
    ("D#", "5B"),
    ("Eb", "5B"),
    ("Gm", "6A"),
    ("A#", "6B"),
    ("Bb", "6B"),
    ("Dm", "7A"),
    ("F", "7B"),
    ("Am", "8A"),
    ("C", "8B"),
    ("Em", "9A"),
    ("G", "9B"),
    ("Bm", "10A"),
    ("D", "10B"),
    ("Gbm", "11A"),
    ("F#m", "11A"),
    ("A", "11B"),
    ("C#m", "12A"),
    ("Dbm", "12A"),
    ("E", "12B"),
];

/// Parse a musical key in any common notation into Camelot `(number 1..12, 'A' minor | 'B' major)`.
/// Accepts Camelot ("8A", "08a"), Open Key ("1m", "12d") and standard notation
/// ("Am", "A minor", "Amin", "G#m", "Bbm", "C", "Cmaj", "F# major", "E♭m").
pub fn parse_key(key: &str) -> Option<(i32, char)> {
    let k: String = key.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if k.is_empty() {
        return None;
    }
    let first = k.chars().next()?;

    // Camelot / Open Key: number + letter
    if first.is_ascii_digit() {
        let digits: String = k.chars().take_while(|c| c.is_ascii_digit()).collect();
        let rest = k[digits.len()..].to_lowercase();
        let num: i32 = digits.parse().ok()?;
        if !(1..=12).contains(&num) {
            return None;
        }
        return match rest.as_str() {
            "a" => Some((num, 'A')),
            "b" => Some((num, 'B')),
            // Open Key 1m = Am = 8A, 1d = C = 8B
            "m" => Some(((num + 6) % 12 + 1, 'A')),
            "d" => Some(((num + 6) % 12 + 1, 'B')),
            _ => None,
        };
    }

    // Standard notation: note letter, optional accidental, optional mode
    let mut chars = k.chars().peekable();
    let note = chars.next()?.to_ascii_uppercase();
    let mut pc: i32 = match note {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    match chars.peek() {
        Some('#') | Some('♯') => {
            pc += 1;
            chars.next();
        }
        Some('b') | Some('♭') => {
            pc -= 1;
            chars.next();
        }
        _ => {}
    }
    let pc = pc.rem_euclid(12) as usize;
    let mode: String = chars.collect::<String>().to_lowercase();
    let minor = match mode.as_str() {
        "" | "maj" | "major" | "ma" | "dur" => false,
        "m" | "min" | "minor" | "mi" | "moll" => true,
        _ => return None,
    };
    // Camelot number by pitch class (C, C#, D, ... B)
    const MINOR: [i32; 12] = [5, 12, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10];
    const MAJOR: [i32; 12] = [8, 3, 10, 5, 12, 7, 2, 9, 4, 11, 6, 1];
    Some(if minor { (MINOR[pc], 'A') } else { (MAJOR[pc], 'B') })
}

/// The key in Camelot ("8A"), or `key` unchanged when it is not a key
pub fn to_camelot(key: &str) -> String {
    match parse_key(key) {
        Some((n, l)) => format!("{n}{l}"),
        None => key.to_string(),
    }
}

/// The key in standard notation ("Am"), or `key` unchanged when it is not a key
pub fn from_camelot(key: &str) -> String {
    let camelot = to_camelot(key);
    CAMELOT_NOTES
        .iter()
        .find(|(_, c)| *c == camelot)
        .map_or_else(|| key.to_string(), |(name, _)| name.to_string())
}

#[cfg(test)]
mod tests {
    use super::{from_camelot, parse_key, to_camelot};

    #[test]
    fn notations() {
        for (k, exp) in [
            ("8A", (8, 'A')),
            ("08a", (8, 'A')),
            ("12B", (12, 'B')),
            ("1m", (8, 'A')),
            ("1d", (8, 'B')),
            ("6m", (1, 'A')),
            ("12m", (7, 'A')),
            ("2d", (9, 'B')),
            ("Am", (8, 'A')),
            ("A minor", (8, 'A')),
            ("Amin", (8, 'A')),
            ("G#m", (1, 'A')),
            ("Abm", (1, 'A')),
            ("Bbm", (3, 'A')),
            ("E♭m", (2, 'A')),
            ("C", (8, 'B')),
            ("Cmaj", (8, 'B')),
            ("F# major", (2, 'B')),
            ("B", (1, 'B')),
            ("Em", (9, 'A')),
            ("Cm", (5, 'A')),
            ("Db", (3, 'B')),
        ] {
            assert_eq!(parse_key(k), Some(exp), "{k}");
        }
        for k in ["", "13A", "0B", "H", "Xm", "8C", "Am7"] {
            assert_eq!(parse_key(k), None, "{k}");
        }
    }

    /// The key converters only knew the exact spellings of one table ("Am", "8A"): "A minor",
    /// "Amin", "1m" or "08a" went through unchanged, and the bogus "Dd" became 3B
    #[test]
    fn converters_understand_every_notation() {
        for k in ["Am", "A minor", "Amin", "1m", "08a", "8A"] {
            assert_eq!(to_camelot(k), "8A", "{k}");
        }
        assert_eq!(to_camelot("A"), "11B");
        assert_eq!(to_camelot("F# major"), "2B");
        assert_eq!(to_camelot("E♭m"), "2A");
        for k in ["8a", "8A", "1m", "A minor"] {
            assert_eq!(from_camelot(k), "Am", "{k}");
        }
        assert_eq!(from_camelot("3B"), "C#");
        // Not a key: left as it was
        for k in ["Dd", "Am7", "13A", ""] {
            assert_eq!(to_camelot(k), k, "{k}");
            assert_eq!(from_camelot(k), k, "{k}");
        }
    }
}
