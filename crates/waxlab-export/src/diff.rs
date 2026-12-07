//! How a Music playlist goes from what the last sync wrote to what it should list now, so a sync
//! with few changes sends Music only those (spec `docs/specs/export-music-scale.md`).

/// What to do with a playlist in Music
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Write {
    /// It lists what it should: nothing to send
    Unchanged,
    /// The tracks from this index on are new at the end: append only them
    Append(usize),
    /// Empty it and fill it again
    Refill,
}

/// The write that takes the playlist from `written` (what the last sync left there, `None` when
/// the store has no list: a store from before this was kept) to `wanted`. `in_music` is how many
/// tracks Music lists now: a count that differs from `written` means the user changed the
/// playlist in Music, or a write stopped midway, and the playlist is filled again in full.
pub fn plan_write<T: PartialEq>(written: Option<&[T]>, in_music: usize, wanted: &[T]) -> Write {
    let Some(written) = written else {
        return Write::Refill;
    };
    if in_music != written.len() {
        return Write::Refill;
    }
    if written == wanted {
        return Write::Unchanged;
    }
    if wanted.len() > written.len() && wanted.starts_with(written) {
        return Write::Append(written.len());
    }
    Write::Refill
}

/// `wanted` in the order tracks joined: the ones `written` before keep their places, the new ones
/// follow at the end (in `wanted`'s order). New tracks then take the append path above.
pub fn joined_order<T: Clone + Eq + std::hash::Hash>(written: &[T], wanted: &[T]) -> Vec<T> {
    use std::collections::HashSet;
    let want: HashSet<&T> = wanted.iter().collect();
    let mut out: Vec<T> = Vec::with_capacity(wanted.len());
    let mut placed: HashSet<&T> = HashSet::with_capacity(wanted.len());
    for t in written {
        if want.contains(t) && placed.insert(t) {
            out.push(t.clone());
        }
    }
    for t in wanted {
        if placed.insert(t) {
            out.push(t.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("T{i}")).collect()
    }

    #[test]
    fn an_unchanged_playlist_is_left_alone() {
        let w = ids(3);
        assert_eq!(plan_write(Some(&w), 3, &w), Write::Unchanged);
    }

    #[test]
    fn one_track_added_to_a_50k_playlist_appends_one() {
        let written = ids(50_000);
        let wanted = ids(50_001);
        assert_eq!(plan_write(Some(&written), 50_000, &wanted), Write::Append(50_000));
    }

    #[test]
    fn a_million_tracks_unchanged_need_no_write() {
        let w = ids(1_000_000);
        assert_eq!(plan_write(Some(&w), 1_000_000, &w.clone()), Write::Unchanged);
    }

    #[test]
    fn removed_or_reordered_tracks_refill() {
        let w = ids(3);
        let removed = vec![w[0].clone(), w[2].clone()];
        let reordered = vec![w[1].clone(), w[0].clone(), w[2].clone()];
        assert_eq!(plan_write(Some(&w), 3, &removed), Write::Refill);
        assert_eq!(plan_write(Some(&w), 3, &reordered), Write::Refill);
        // Removed one and added one: same length, not a prefix
        let swapped = vec![w[0].clone(), w[1].clone(), "N".to_string()];
        assert_eq!(plan_write(Some(&w), 3, &swapped), Write::Refill);
    }

    #[test]
    fn a_count_in_music_that_differs_refills() {
        let w = ids(3);
        // Edited in Music, or an append stopped midway: never appended twice
        assert_eq!(plan_write(Some(&w), 2, &w), Write::Refill);
        assert_eq!(plan_write(Some(&w), 4, &ids(4)), Write::Refill);
    }

    #[test]
    fn a_store_without_the_list_refills_once() {
        assert_eq!(plan_write::<String>(None, 3, &ids(3)), Write::Refill);
    }

    #[test]
    fn the_joined_order_keeps_old_tracks_in_place_and_adds_new_at_the_end() {
        let written = vec!["b", "a", "c"];
        // The library lists by artist: "aa" sorts first, "c" is gone
        let wanted = vec!["a", "aa", "b"];
        let order = joined_order(&written, &wanted);
        assert_eq!(order, ["b", "a", "aa"]);
        assert_eq!(plan_write(Some(&["b", "a"][..]), 2, &order), Write::Append(2));
    }

    #[test]
    fn the_joined_order_of_a_first_sync_is_the_wanted_order() {
        assert_eq!(joined_order(&[] as &[&str], &["x", "y"]), ["x", "y"]);
    }
}
