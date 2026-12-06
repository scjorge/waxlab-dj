//! Values read the same way in every format: star ratings, BPM and the musical key.

use crate::{Field, TagImpl};

/// A rating saved as a percentage (20, 40, 60, 80, 100: Vorbis comments, MP4 `rate`) or as 1 to 5
/// stars (foobar2000), rounded to 1 to 5 stars. 0, or anything else, is no rating.
pub(crate) fn rating_from_percent(raw: &str) -> Option<u8> {
    let v = raw.trim().parse::<u32>().ok()?;
    match v {
        1..=5 => Some(v as u8),
        6..=100 => Some(((v as f32 / 20.0).round() as u8).clamp(1, 5)),
        _ => None,
    }
}

/// Save a rating as 20 to 100 under `key` (0 removes it), and as Windows Media Player's
/// (1, 64, 128, 192, 255) under "RATING WMP"
pub(crate) fn set_percent_rating<T: TagImpl + ?Sized>(tag: &mut T, key: &str, rating: u8, overwrite: bool) {
    let rating = rating.min(5);
    if rating > 0 {
        tag.set_raw(key, vec![(rating * 20).to_string()], overwrite);
    } else {
        tag.remove_raw(key);
    }
    if overwrite || tag.get_raw("RATING WMP").is_none() {
        tag.remove_raw("RATING WMP");
        if rating > 0 {
            let value = match rating {
                1 => 1,
                5 => 255,
                i => (i - 1) * 64,
            };
            tag.set_raw("RATING WMP", vec![value.to_string()], overwrite);
        }
    }
}

/// First non-empty value of `field`, else of the non-standard names in `fallback` (eg. ID3
/// `TXXX:BPM` / `TXXX:INITIALKEY` written by some DJ apps), without NULs and spaces
fn first_value(tag: &(impl TagImpl + ?Sized), field: Field, fallback: &[&str]) -> Option<String> {
    tag.get_field(field)
        .into_iter()
        .chain(fallback.iter().filter_map(|name| tag.get_raw(name)))
        .flatten()
        .map(|v| v.replace('\0', "").trim().to_string())
        .find(|v| !v.is_empty())
}

/// The BPM of a tag (decimals with `.` or `,`, as some apps write "89,5"), if it is a positive
/// number. The one reading the Library and the Tag view share.
pub fn read_bpm(tag: &(impl TagImpl + ?Sized)) -> Option<f64> {
    first_value(tag, Field::BPM, &["BPM", "TEMPO"])?
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|b| b.is_finite() && *b > 0.0)
}

/// The musical key of a tag, as written (`8A`, `Am`, `1m`…)
pub fn read_key(tag: &(impl TagImpl + ?Sized)) -> Option<String> {
    first_value(tag, Field::Key, &["INITIALKEY", "KEY"])
}

#[cfg(test)]
mod rating_tests {
    use super::rating_from_percent as r;

    /// `RATING=0` (Vorbis, MP4 `rate`) is no rating; it was read as 1 star
    #[test]
    fn zero_is_no_rating() {
        assert_eq!(r("0"), None);
        assert_eq!(r(""), None);
        assert_eq!(r("abc"), None);
    }

    /// foobar2000 writes `RATING` as 1 to 5 stars: 5 was read as 1 star (5 / 20 = 0)
    #[test]
    fn one_to_five_are_stars() {
        for v in 1..=5u8 {
            assert_eq!(r(&v.to_string()), Some(v));
        }
    }

    #[test]
    fn percentages_round_to_the_nearest_star() {
        assert_eq!(r("20"), Some(1));
        assert_eq!(r("40"), Some(2));
        assert_eq!(r("50"), Some(3));
        assert_eq!(r("60"), Some(3));
        assert_eq!(r("80"), Some(4));
        assert_eq!(r("100"), Some(5));
        assert_eq!(r(" 100 "), Some(5));
        assert_eq!(r("101"), None);
    }
}
