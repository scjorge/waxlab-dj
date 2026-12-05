use anyhow::Error;
use chrono::NaiveDate;
use reqwest::blocking::Client;
use scraper::{ElementRef, Html, Selector};
use waxlab_tagger::{
    supported_tags, AudioFileInfo, AutotaggerSource, AutotaggerSourceBuilder, MatchingUtils, PlatformInfo,
    SupportedTag, TaggerConfig, Track, TrackMatch, TrackNumber,
};

pub struct Traxsource {
    client: Client,
}

/// A CSS selector written in the code
fn sel(css: &str) -> Result<Selector, Error> {
    Selector::parse(css).map_err(|e| anyhow!("invalid selector {css}: {e}"))
}

/// First element matching `css` under `el`
fn select_first<'a>(el: ElementRef<'a>, css: &str) -> Option<ElementRef<'a>> {
    el.select(&sel(css).ok()?).next()
}

/// First text node of the first element matching `css`
fn first_text(el: ElementRef, css: &str) -> Option<String> {
    select_first(el, css)?.text().next().map(String::from)
}

/// `/track/123/name` → `123`
fn id_from_href(href: &str, prefix: &str) -> Option<String> {
    let rest = href.strip_prefix(prefix)?;
    Some(rest.split('/').next()?.to_string())
}

fn minify(data: &str) -> Result<String, Error> {
    Ok(String::from_utf8(minify_html::minify(
        data.as_bytes(),
        &minify_html::Cfg::new(),
    ))?)
}

/// Tracks of a search results page. A row Traxsource changed (missing title, link...) is skipped;
/// a page without the results list is an error, never a panic (R-034).
pub(crate) fn parse_search(html: &str) -> Result<Vec<Track>, Error> {
    let document = Html::parse_document(html);
    let track_list = document
        .select(&sel("div#searchTrackList")?)
        .next()
        .ok_or(anyhow!("No results!"))?;
    let rows = sel("div.trk-row")?;
    Ok(track_list
        .select(&rows)
        .filter_map(|row| {
            let track = parse_search_row(row);
            if track.is_none() {
                debug!("Traxsource: skipping a search row it could not read");
            }
            track
        })
        .collect())
}

fn parse_search_row(row: ElementRef) -> Option<Track> {
    // Title, version, duration
    let title_elem = select_first(row, "div.title")?;
    let title_vec = title_elem.text().collect::<Vec<_>>();
    let title = title_vec.first()?.to_string();
    let (version, duration) = match title_vec.as_slice() {
        [_, version, duration] => {
            // Remove space at end because of duration
            let mut v = version.to_string();
            v.pop();
            (Some(v), MatchingUtils::parse_duration(duration).ok()?)
        }
        [_, duration, ..] => (None, MatchingUtils::parse_duration(duration).ok()?),
        _ => return None,
    };

    // URL, ID
    let title_href = select_first(title_elem, "a")?.value().attr("href")?;
    let track_id = id_from_href(title_href, "/track/")?;
    let url = format!("https://www.traxsource.com{}", title_href);

    let artists: Vec<String> = row
        .select(&sel("div.artists a").ok()?)
        .filter_map(|e| e.text().next().map(String::from))
        .collect();
    let label = first_text(row, "div.label");

    // Key, BPM
    let key_bpm_values = select_first(row, "div.key-bpm")
        .map(|e| e.text().collect::<Vec<_>>())
        .unwrap_or_default();
    let (key, bpm) = match key_bpm_values.as_slice() {
        [key, bpm] => (
            Some(key.replace("maj", "").replace("min", "m")),
            bpm.parse::<i64>().ok(),
        ),
        _ => (None, None),
    };

    let genre = first_text(row, "div.genre");
    let release_date = first_text(row, "div.r-date")
        .map(|raw| raw.replace("Pre-order for ", "").trim().to_owned())
        .and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());
    let art_url = select_first(row, "div.thumb img")
        .and_then(|e| e.attr("src"))
        .map(String::from);

    Some(Track {
        platform: "traxsource".to_string(),
        version,
        artists,
        bpm,
        key,
        title,
        url,
        album_artists: vec![],
        label,
        release_date,
        genres: genre.map(|g| vec![g]).unwrap_or_default(),
        track_id: Some(track_id),
        release_id: None,
        duration: duration.into(),
        thumbnail: art_url,
        ..Default::default()
    })
}

/// Album name and release id from a track page; returns the release page URL
pub(crate) fn parse_track_page(html: &str, track: &mut Track) -> Result<String, Error> {
    let document = Html::parse_document(html);
    let album_element = document
        .select(&sel("div.ttl-info.ellip a")?)
        .next()
        .ok_or(anyhow!("Traxsource: no album on the track page"))?;
    let album_url = album_element
        .value()
        .attr("href")
        .ok_or(anyhow!("Traxsource: album without link"))?;
    track.album = album_element.text().next().map(String::from);
    track.release_id = id_from_href(album_url, "/title/");
    Ok(album_url.to_string())
}

/// Catalog number, album artists, track number / total and art from a release page; returns the
/// art URL
pub(crate) fn parse_release_page(html: &str, track: &mut Track) -> Result<Option<String>, Error> {
    let document = Html::parse_document(html);
    let root = document.root_element();

    // Catalog number
    if let Some(rdate) = select_first(root, "div.cat-rdate") {
        let release_date = rdate.text().collect::<Vec<_>>().join(" ");
        let rd_split = release_date.split(" | ").collect::<Vec<_>>();
        track.catalog_number = match rd_split.as_slice() {
            [catalog, _, ..] => Some(catalog.trim().to_string()),
            _ => None,
        };
    }

    // Album artists
    if let Some(artists) = select_first(root, "h1.artists") {
        let text = artists.text().collect::<Vec<_>>().join(" ");
        track.album_artists = text.split(',').map(|i| i.trim().to_string()).collect();
    }

    // Track number
    if let Some(track_id) = track.track_id.as_ref() {
        let number = select_first(root, &format!("div.trk-row.ptk-{track_id}"))
            .and_then(|row| select_first(row, "div.tnum"))
            .map(|e| e.text().collect::<Vec<_>>().join(""));
        if let Some(Ok(tn)) = number.map(|n| n.trim().parse()) {
            track.track_number = Some(TrackNumber::Number(tn));
        }
    }

    // Track total
    track.track_total = Some(document.select(&sel("div.trk-row.play-trk")?).count() as u16);

    // Album art
    let art_url = select_first(root, "div.t-image img")
        .and_then(|e| e.value().attr("src"))
        .map(String::from);
    track.art = art_url.clone();
    Ok(art_url)
}

impl Traxsource {
    pub fn new() -> Result<Traxsource, Error> {
        let client = waxlab_shared::http::blocking()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:85.0) Gecko/20100101 Firefox/85.0")
            .build()?;
        Ok(Traxsource { client })
    }

    pub fn search_tracks(&self, query: &str) -> Result<Vec<Track>, Error> {
        debug!("Q: {}", query);
        let data = self
            .client
            .get("https://www.traxsource.com/search/tracks")
            .query(&[("term", query)])
            .send()?
            .text()?;
        parse_search(&minify(&data)?)
    }

    // Tracks in search don't have album name and art
    pub fn extend_track_traxsource(&self, track: &mut Track, album_meta: bool, album_art: bool) -> Result<(), Error> {
        let data = self.client.get(&track.url).send()?.text()?;
        let album_url = parse_track_page(&minify(&data)?, track)?;

        // Album metadata
        if !album_meta {
            return Ok(());
        }
        let data = self
            .client
            .get(format!("https://www.traxsource.com{}", album_url))
            .send()?
            .text()?;
        let art_url = parse_release_page(&minify(&data)?, track)?;

        // Pre fetch album art since traxsource changed something
        if let (true, Some(art_url)) = (album_art, art_url) {
            self.client
                .get(art_url)
                .header("Referer", "https://www.traxsource.com/")
                .send()
                .ok();
        }

        Ok(())
    }
}

impl AutotaggerSource for Traxsource {
    fn match_track(&mut self, info: &AudioFileInfo, config: &TaggerConfig) -> Result<Vec<TrackMatch>, Error> {
        // Search
        let query = format!("{} {}", info.artist()?, MatchingUtils::clean_title(info.title()?));
        let tracks = self.search_tracks(&query)?;
        Ok(MatchingUtils::match_track(&info, &tracks, &config, true))
    }

    fn extend_track(&mut self, track: &mut Track, config: &TaggerConfig) -> Result<(), Error> {
        Self::extend_track_traxsource(
            &self,
            track,
            config.any_tag_enabled(&supported_tags!(
                CatalogNumber,
                TrackNumber,
                AlbumArt,
                TrackTotal,
                AlbumArtist
            )),
            config.tag_enabled(SupportedTag::AlbumArt),
        )?;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct TraxsourceBuilder;

impl AutotaggerSourceBuilder for TraxsourceBuilder {
    fn new() -> TraxsourceBuilder {
        TraxsourceBuilder
    }

    fn get_source(&mut self, _config: &TaggerConfig) -> Result<Box<dyn AutotaggerSource>, Error> {
        Ok(Box::new(Traxsource::new()?))
    }

    fn info(&self) -> PlatformInfo {
        PlatformInfo {
            id: "traxsource".to_string(),
            name: "Traxsource".to_string(),
            description: "Overall more specialized in House".to_string(),
            icon: include_bytes!("../assets/traxsource.png"),
            max_threads: 1,
            version: "1.0.0".to_string(),
            custom_options: Default::default(),
            requires_auth: false,
            supported_tags: supported_tags!(
                Version,
                Artist,
                BPM,
                Key,
                Title,
                URL,
                Label,
                ReleaseDate,
                Genre,
                TrackId,
                Duration,
                Album,
                ReleaseId,
                CatalogNumber,
                AlbumArtist,
                TrackNumber,
                TrackTotal,
                AlbumArt
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: &str = r#"<div class="trk-row"><div class="title"><a href="/track/123/song">Song</a> Extended Mix <span>6:01</span></div>
        <div class="artists"><a>Artist A</a><a>Artist B</a></div><div class="label">Label X</div>
        <div class="key-bpm">Amin</div><div class="key-bpm">124</div><div class="genre">House</div>
        <div class="r-date">2023-05-01</div><div class="thumb"><img src="https://img/1.jpg"></div></div>"#;

    /// R-034: a results page Traxsource changed (a row without title or link, or no results list)
    /// panicked the tagging thread on `.next().unwrap()`
    #[test]
    fn r034_a_changed_page_is_an_error_or_a_skipped_row_never_a_panic() {
        assert!(parse_search("<html><body>new layout</body></html>").is_err());
        let page = format!(
            r#"<div id="searchTrackList"><div class="trk-row"><span>no title</span></div>
            <div class="trk-row"><div class="title">Only text</div></div>{ROW}</div>"#
        );
        let tracks = parse_search(&page).unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].track_id.as_deref(), Some("123"));
        assert_eq!(tracks[0].title, "Song");

        let mut track = Track::default();
        assert!(parse_track_page("<html></html>", &mut track).is_err());
        assert!(parse_release_page("<html></html>", &mut track).unwrap().is_none());
    }
}
