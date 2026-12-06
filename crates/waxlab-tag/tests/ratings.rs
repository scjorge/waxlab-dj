//! Star ratings read from what other apps write.
use waxlab_tag::id3::{ID3Popularimeter, ID3Tag};
use waxlab_tag::TagImpl;

/// A POPM frame with rating 0 means "unrated" (MusicBee and Windows Media Player keep only the
/// play counter in it): it was read as 1 star, and the converter then wrote that star into the copy
#[test]
fn popm_rating_zero_is_no_rating() {
    let mut t = ID3Tag::load_or_new("/nonexistent/ratings.mp3");
    t.set_popularimeter(&ID3Popularimeter::new("app@example", 0, 12));
    assert_eq!(t.get_rating(), None);
}

#[test]
fn popm_ratings_round_trip() {
    for stars in 1..=5u8 {
        let mut t = ID3Tag::load_or_new("/nonexistent/ratings.mp3");
        t.set_rating(stars, true);
        assert_eq!(t.get_rating(), Some(stars), "{stars} stars");
    }
}

/// A rating above 5 overflowed `rating * 51` (u8) and wrapped to a random star count
#[test]
fn a_rating_above_five_is_saved_as_five() {
    let mut t = ID3Tag::load_or_new("/nonexistent/ratings.mp3");
    t.set_rating(9, true);
    assert_eq!(t.get_rating(), Some(5));
}
