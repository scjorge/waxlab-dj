//! Matching a local file to the tracks a platform returned: title cleanup, artist and duration
//! checks, fuzzy accuracy and the order of several matches.

use crate::{literal_regex, AudioFileInfo, MultipleMatchesSort, TaggerConfig, Track, TrackMatch};
use anyhow::Error;
use std::cmp::Ordering;
use std::time::Duration;
use strsim::normalized_levenshtein;
use unidecode::unidecode;

const ATTRIBUTES_TO_REMOVE: [&'static str; 23] = [
    "(intro)",
    "(clean)",
    "(intro clean)",
    "(dirty)",
    "(intro dirty)",
    "(clean extended)",
    "(intro outro)",
    "(extended)",
    "(instrumental)",
    "(quick hit)",
    "(club version)",
    "(radio version)",
    "(club)",
    "(radio)",
    "(main)",
    "(radio edit)",
    "(ck cut)",
    "(super cut)",
    "(mega cutz)",
    "(snip hitz)",
    "(jd live cut)",
    "(djcity intro)",
    "(vdj jd edit)",
];

pub struct MatchingUtils;
impl MatchingUtils {
    /// Clean title for searching
    pub fn clean_title(input: &str) -> String {
        let input = Self::clean_title_step1(input);
        let input = Self::clean_title_step2(&input);
        let input = Self::clean_title_step3(&input);
        let input = Self::clean_title_step4(&input);
        // Trim and clean again
        let input = Self::clean_title_step1(&input);
        let input = Self::clean_title_step5(&input);
        // Trim and clean again
        Self::clean_title_step1(&input)
    }

    /// Step 1: lowercase,remove dashes and double spaces because of search engines
    fn clean_title_step1(input: &str) -> String {
        let mut input = input.to_lowercase().replace("-", " ");
        while input.contains("  ") {
            input = input.replace("  ", " ");
        }
        input.trim().to_string()
    }

    /// Step 2: Remove initial a/an/the
    fn clean_title_step2(input: &str) -> String {
        let re = literal_regex(r"^(a|an|the) ");
        re.replace(input, "").into_owned()
    }

    /// Step 3: Remove original mix/edit/version
    fn clean_title_step3(input: &str) -> String {
        let re = literal_regex(r"((\(|\[)*)original( (mix|version|edit))*((\)|\])*)$");
        re.replace(input, "").into_owned()
    }

    /// Step 4: Remove attributes
    fn clean_title_step4(input: &str) -> String {
        let mut input = input.to_string();
        for t in &ATTRIBUTES_TO_REMOVE {
            input = input.replace(t, "");
        }
        input
    }

    /// Step 5: Remove feat/ft
    fn clean_title_step5(input: &str) -> String {
        let re = literal_regex(r" (\(|\[)?(feat|ft)\.? .+?(\)|\]|\(|$)");
        re.replace(input, "").into_owned()
    }

    /// Step 6: Remove the word "edit" (not inside other words: "credit")
    fn clean_title_step6(input: &str) -> String {
        literal_regex(r"\bedit\b").replace_all(input, "").into_owned()
    }

    /// Step 7: Remove special characters
    fn clean_title_step7(input: &str) -> String {
        Self::remove_special(input)
    }

    /// Remove spacial characters
    pub fn remove_special(input: &str) -> String {
        let special = ".,()[]&_\"'-/\\^";
        let mut out = input.to_string();
        for c in special.chars() {
            out = out.replace(c, "");
        }
        out = out.replace("  ", " ");
        unidecode(out.trim())
    }

    /// Clean list of artists (empty names dropped: they would match anything)
    pub fn clean_artists(input: &Vec<String>) -> Vec<String> {
        let mut clean: Vec<String> = input
            .into_iter()
            .map(|a| MatchingUtils::remove_special(&a.to_lowercase()).trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        clean.sort();
        clean
    }

    /// Clean title for matching, removes special characters etc
    pub fn clean_title_matching(input: &str) -> String {
        let input = MatchingUtils::clean_title(input);
        let input = Self::clean_title_step6(&input);
        Self::clean_title_step7(&input)
    }

    /// Clean artist for searching on platforms
    pub fn clean_artist_searching(input: &str) -> String {
        let out = Self::clean_title_step1(&input.to_lowercase());
        // Remove potential feat.
        let out = Self::clean_title_step5(&out);
        out.trim().to_string()
    }

    /// Match atleast 1 artist
    pub fn match_artist(a: &Vec<String>, b: &Vec<String>, strictness: f64) -> bool {
        // Exact match atleast 1 artist
        let clean_a = MatchingUtils::clean_artists(a);
        let clean_b = MatchingUtils::clean_artists(b);
        for artist in &clean_a {
            if clean_b.contains(&artist) {
                return true;
            }
        }

        if clean_a.is_empty() || clean_b.is_empty() {
            return false;
        }

        // A whole name inside the other side's names (for separator problems: "A & B" vs "A"),
        // never part of a word ("mo" is not in "moby")
        let words = |names: &[String]| format!(" {} ", names.join(" "));
        let (joined_a, joined_b) = (words(&clean_a), words(&clean_b));
        let inside = |name: &String, joined: &str| joined.contains(&format!(" {name} "));
        if clean_b.iter().any(|n| inside(n, &joined_a)) || clean_a.iter().any(|n| inside(n, &joined_b)) {
            return true;
        }

        // Fuzzy, both sides joined the same way
        let acc = normalized_levenshtein(joined_a.trim(), joined_b.trim());
        if acc >= strictness {
            return true;
        }

        false
    }

    /// Do exact matches on each step of track cleaning
    pub fn match_track_exact_fallback(
        info: &AudioFileInfo,
        tracks: &Vec<Track>,
        config: &TaggerConfig,
        match_artist: bool,
    ) -> Vec<Track> {
        let cleaning_steps = [
            Self::clean_title_step1,
            Self::clean_title_step2,
            Self::clean_title_step3,
            Self::clean_title_step4,
            Self::clean_title_step5,
            Self::clean_title_step6,
            Self::clean_title_step7,
        ];

        // Execute cleaning steps in order
        let clean_steps = |steps: usize, input: &str| -> String {
            let mut input = input.to_string();
            for i in 0..steps {
                input = cleaning_steps[i](&input);
            }
            input
        };

        // Get title
        let title: &str = match info.title() {
            Ok(title) => title,
            Err(_) => return vec![],
        };

        // Match: a track counts once, at the first cleanup step where the titles are equal
        let mut output = vec![];
        for track in tracks {
            if !MatchingUtils::match_duration(info, track, config) {
                continue;
            }
            let full_title = track.full_title();
            let same_title =
                (0..cleaning_steps.len()).any(|steps| clean_steps(steps, title) == clean_steps(steps, &full_title));
            if same_title
                && (!match_artist || MatchingUtils::match_artist(&info.artists, &track.artists, config.strictness))
            {
                output.push(track.to_owned());
            }
        }
        output
    }

    /// Default track matching algo (v2 with exact match fallabck)
    /// NOTE: Output is unsorted, sorted later in AT
    pub fn match_track(
        info: &AudioFileInfo,
        tracks: &Vec<Track>,
        config: &TaggerConfig,
        match_artist: bool,
    ) -> Vec<TrackMatch> {
        // Exact fallback match
        let mut output = vec![];
        output.extend(
            MatchingUtils::match_track_exact_fallback(info, tracks, config, match_artist)
                .into_iter()
                .map(|t| TrackMatch::new(1.0, t)),
        );
        if !config.fetch_all_results && !output.is_empty() {
            return output;
        }

        // Get clean title
        let clean_title = match info.title() {
            Ok(title) => title,
            Err(_) => return output,
        };
        let clean_title = MatchingUtils::clean_title_matching(clean_title);

        // Fuzzy match - value, track
        let mut fuzz: Vec<(f64, &Track)> = vec![];
        for track in tracks {
            if !MatchingUtils::match_duration(info, track, config) {
                continue;
            }
            // Artist
            if match_artist {
                if !MatchingUtils::match_artist(&info.artists, &track.artists, config.strictness) {
                    continue;
                }
            }
            // Match title
            let clean = MatchingUtils::clean_title_matching(&track.full_title());
            let l = normalized_levenshtein(&clean, &clean_title);
            if l >= config.strictness {
                fuzz.push((l, track));
            }
        }
        // Empty array
        if fuzz.is_empty() {
            return output;
        }

        output.extend(
            fuzz.into_iter()
                .map(|(acc, track)| TrackMatch::new(acc, track.to_owned())),
        );
        output
    }

    /// Sort matched tracks: best accuracy first; Oldest/Newest order equally good matches by
    /// release date, undated ones last. A total order (a partial one can make sorting panic).
    pub fn sort_tracks(tracks: &mut Vec<TrackMatch>, config: &TaggerConfig) {
        let by_date = |a: &TrackMatch, b: &TrackMatch| match (&a.track.release_date, &b.track.release_date) {
            (Some(x), Some(y)) if config.multiple_matches == MultipleMatchesSort::Newest => y.cmp(x),
            (Some(x), Some(y)) => x.cmp(y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        tracks.sort_by(|a, b| {
            let accuracy = b.accuracy.total_cmp(&a.accuracy);
            match config.multiple_matches {
                MultipleMatchesSort::Default => accuracy,
                _ => accuracy.then_with(|| by_date(a, b)),
            }
        });
    }

    /// Match duration
    pub fn match_duration(info: &AudioFileInfo, track: &Track, config: &TaggerConfig) -> bool {
        // Disabled
        let Some(duration) = info.duration.filter(|_| config.match_duration) else {
            return true;
        };
        //  No duration available
        if duration == Duration::ZERO || track.duration == Duration::ZERO {
            return true;
        }
        let diff = (duration.as_secs() as i64 - track.duration.as_secs() as i64).abs() as u64;
        diff <= config.max_duration_difference
    }

    /// Parse duration from String
    pub fn parse_duration(input: &str) -> Result<Duration, Error> {
        let clean = input.replace("(", "").replace(")", "");
        let mut parts = clean.trim().split(":").collect::<Vec<&str>>();
        parts.reverse();
        let mut seconds: u64 = parts.first().ok_or(anyhow!("Invalid timestamp!"))?.parse()?;
        if parts.len() > 1 {
            seconds += parts[1].parse::<u64>()? * 60;
        }
        if parts.len() > 2 {
            seconds += parts[2].parse::<u64>()? * 3600;
        }
        Ok(Duration::from_secs(seconds))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AudioFileFormat, FileTaggedStatus};
    use chrono::NaiveDate;

    fn file(title: &str, artists: &[&str], secs: u64) -> AudioFileInfo {
        AudioFileInfo {
            title: Some(title.to_string()),
            artists: artists.iter().map(|a| a.to_string()).collect(),
            format: AudioFileFormat::MP3,
            path: "song.mp3".into(),
            isrc: None,
            duration: Some(Duration::from_secs(secs)),
            track_number: None,
            tagged: FileTaggedStatus::Untagged,
            tags: Default::default(),
        }
    }

    fn track(title: &str, artists: &[&str], secs: u64, date: Option<(i32, u32)>) -> Track {
        Track {
            title: title.to_string(),
            artists: artists.iter().map(|a| a.to_string()).collect(),
            duration: Duration::from_secs(secs),
            release_date: date.and_then(|(y, m)| NaiveDate::from_ymd_opt(y, m, 1)),
            ..Default::default()
        }
    }

    // Oldest/Newest compared dates only and called a missing date "equal" to every date: not an
    // order (sorting can panic) and a weak fuzzy match beat an exact one
    #[test]
    fn date_sort_keeps_the_best_matches_first_and_is_a_total_order() {
        let mut matches = Vec::new();
        for i in 0..40u32 {
            let date = (i % 3 != 0).then_some((2000 + (i * 7 % 23) as i32, 1 + i % 12));
            let accuracy = if i % 4 == 0 { 1.0 } else { 0.75 };
            matches.push(TrackMatch::new(accuracy, track(&format!("t{i}"), &["a"], 0, date)));
        }
        for sort in [MultipleMatchesSort::Oldest, MultipleMatchesSort::Newest] {
            let config = TaggerConfig {
                multiple_matches: sort.clone(),
                ..Default::default()
            };
            let mut sorted = matches.clone();
            MatchingUtils::sort_tracks(&mut sorted, &config);
            let exact = sorted.iter().take_while(|m| m.accuracy == 1.0).count();
            assert_eq!(exact, 10, "exact matches come first");
            for group in [&sorted[..exact], &sorted[exact..]] {
                let dates: Vec<_> = group.iter().map(|m| m.track.release_date).collect();
                let dated = dates.iter().take_while(|d| d.is_some()).count();
                assert!(dates[dated..].iter().all(|d| d.is_none()), "undated last: {dates:?}");
                let ordered = dates[..dated].windows(2).all(|w| match sort {
                    MultipleMatchesSort::Oldest => w[0] <= w[1],
                    _ => w[0] >= w[1],
                });
                assert!(ordered, "{dates:?}");
            }
        }
    }

    // "Match duration" was checked by the exact matches only: a fuzzy match of the wrong length passed
    #[test]
    fn fuzzy_matches_respect_the_duration_check() {
        let config = TaggerConfig {
            match_duration: true,
            max_duration_difference: 30,
            ..Default::default()
        };
        let info = file("Song Nme", &["Artist"], 300);
        let far = track("Song Name", &["Artist"], 100, None);
        let near = track("Song Name", &["Artist"], 310, None);
        let found = MatchingUtils::match_track(&info, &vec![far, near.clone()], &config, true);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].track, near);
    }

    // Artists matched as plain substrings: "Mo" matched "Moby", and an empty name matched anything
    #[test]
    fn artists_match_as_whole_names() {
        let s = 0.9;
        let v = |a: &[&str]| a.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(!MatchingUtils::match_artist(&v(&["Moby"]), &v(&["Mo"]), s));
        assert!(!MatchingUtils::match_artist(&v(&["Moby"]), &v(&[""]), s));
        assert!(!MatchingUtils::match_artist(&v(&[""]), &v(&["Moby"]), s));
        assert!(MatchingUtils::match_artist(
            &v(&["Kid Cudi & MGMT"]),
            &v(&["Kid Cudi"]),
            s
        ));
        assert!(MatchingUtils::match_artist(
            &v(&["MGMT", "Kid Cudi"]),
            &v(&["kid cudi"]),
            s
        ));
        // Fuzzy: both sides joined the same way (one side used ", ", lowering the score)
        assert!(MatchingUtils::match_artist(
            &v(&["Daft Punk", "Pharrell"]),
            &v(&["Daft Punkk", "Pharell"]),
            0.86
        ));
    }

    // "The/A/An" was never removed (the pattern wanted a space before it) and "edit" was cut out
    // of words ("Credit" -> "Cr")
    #[test]
    fn title_cleanup_removes_articles_and_only_the_word_edit() {
        assert_eq!(MatchingUtils::clean_title("The Night"), "night");
        assert_eq!(MatchingUtils::clean_title("An Answer"), "answer");
        assert_eq!(MatchingUtils::clean_title("Theory"), "theory");
        assert_eq!(MatchingUtils::clean_title_matching("Credit Card"), "credit card");
        assert_eq!(MatchingUtils::clean_title_matching("Song (Edit)"), "song");
    }

    // A track matched by several cleanup steps was returned once per step
    #[test]
    fn exact_matches_are_not_repeated() {
        let info = file("Song", &["Artist"], 0);
        let found = MatchingUtils::match_track_exact_fallback(
            &info,
            &vec![track("Song", &["Artist"], 0, None)],
            &TaggerConfig::default(),
            true,
        );
        assert_eq!(found.len(), 1);
    }
}
