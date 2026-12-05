// Phase 5: no panics in production code (tests may unwrap)
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]
use anyhow::Context;
#[macro_use]
extern crate log;

use anyhow::Error;
use clap::{Parser, Subcommand};
use convert_case::{Case, Casing};
use std::fs::File;
use std::path::PathBuf;
use std::sync::Arc;
use waxlab_app::autotag::{self, TaggerConfigs};
use waxlab_app::library::SqliteLibrary;
use waxlab_app::{loudness, renamer, AppContext};
use waxlab_autotag::audiofeatures::AudioFeaturesConfig;
use waxlab_autotag::TaggerConfigExt;
use waxlab_loudness::{ApplyMode, GainMode, LoudnessConfig};
use waxlab_platforms::spotify::Spotify;
use waxlab_renamer::RenamerConfig;
use waxlab_shared::{COMMIT, VERSION};
use waxlab_tagger::{SupportedTag, TaggerConfig};
use waxlab_ui::StartContext;

mod output;

/// The use cases' context for one CLI run: real disk, ffmpeg and library; events to the terminal
fn context(dry_run: bool) -> AppContext {
    AppContext::real(Arc::new(SqliteLibrary), Arc::new(output::CliEvents { dry_run }))
}

fn runtime() -> anyhow::Result<tokio::runtime::Runtime> {
    tokio::runtime::Runtime::new().context("Failed starting the async runtime!")
}

fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e:#}");
            error!("{e:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Default configs
    if cli.autotagger_config {
        let config = serde_json::to_string_pretty(&TaggerConfig::custom_default())
            .context("Failed serializing default config!")?;
        println!("{config}");
        return Ok(());
    }
    if cli.audiofeatures_config {
        let config =
            serde_json::to_string_pretty(&AudioFeaturesConfig::default()).context("Failed serializing config!")?;
        println!("{config}");
        return Ok(());
    }

    let Some(action) = cli.action.clone() else {
        println!("No action. Use waxlab-dj-cli --help to print help.");
        return Ok(());
    };

    // Setup logging
    waxlab_shared::setup();
    info!(
        "\n\nStarting WaxLab DJ v{VERSION} Commit: {COMMIT} OS: {}\n\n",
        std::env::consts::OS
    );

    match &action {
        Actions::Autotagger { path, .. } => {
            let mut config = action.get_at_config().context("Failed loading config file!")?;
            debug!("{:?}", config);
            // A folder or an M3U playlist file
            config.path = Some(path.clone());
            let run = autotag::start(&context(false), TaggerConfigs::AutoTagger(config), None, None)
                .context("Failed starting the tagger!")?;
            let _ = run.join();
        }
        Actions::Audiofeatures {
            path,
            config,
            client_id,
            client_secret,
            no_subfolders,
        } => {
            let file = File::open(config).context("Failed reading config file!")?;
            let mut config: AudioFeaturesConfig =
                serde_json::from_reader(&file).context("Failed parsing config file!")?;
            if *no_subfolders {
                config.include_subfolders = false;
            }
            config.path = Some(path.clone());
            let spotify = Spotify::try_cached_token(client_id, client_secret)
                .context("Spotify unauthorized, please run the authorize-spotify option or login to Spotify in UI at least once!")?;
            let run = autotag::start(
                &context(false),
                TaggerConfigs::AudioFeatures(config),
                None,
                Some(spotify),
            )
            .context("Failed starting Audio Features!")?;
            let _ = run.join();
        }
        // Spotify OAuth flow
        Actions::AuthorizeSpotify {
            client_id,
            client_secret,
            prompt,
            expose,
        } => {
            let (auth_url, client) =
                Spotify::generate_auth_url(client_id, client_secret).context("Failed generating auth URL!")?;
            println!("\nPlease go to the following URL and authorize WaxLab DJ:\n{auth_url}");
            // should cache the token
            match prompt {
                true => {
                    println!("\nEnter the URL you were redirected to and press enter: ");
                    let mut url = String::new();
                    std::io::stdin()
                        .read_line(&mut url)
                        .context("Couldn't read from stdin!")?;
                    let _spotify =
                        Spotify::auth_token_code(client, url.trim()).context("Spotify authentication failed!")?;
                }
                false => {
                    let expose = *expose;
                    std::thread::spawn(move || {
                        if let Err(e) = waxlab_ui::start_all(StartContext {
                            server_mode: true,
                            start_path: None,
                            expose,
                            browser: false,
                        }) {
                            error!("Failed starting server: {e:#}");
                            std::process::exit(1);
                        }
                    });
                    let _spotify = Spotify::auth_server(client).context("Spotify authentication failed!")?;
                }
            }
            info!("Succesfully authorized Spotify!");
            // Exit because of webserver
            std::process::exit(0);
        }
        Actions::Renamer {
            path,
            output,
            template,
            copy,
            no_subfolders,
            preview,
            overwrite,
            separator,
            keep_subfolders,
        } => {
            let config = RenamerConfig {
                path: path.to_owned(),
                out_dir: output.to_owned(),
                template: template.to_string(),
                copy: *copy,
                subfolders: !*no_subfolders,
                overwrite: *overwrite,
                separator: separator.to_string(),
                keep_subfolders: *keep_subfolders,
            };
            if *preview {
                let names = renamer::plan(&config).context("Failed generating filenames!")?;
                for (i, (from, to)) in names.iter().enumerate() {
                    println!("{}. {:?} -> {:?}", i + 1, from, to);
                }
                return Ok(());
            }
            let ctx = context(false);
            runtime()?.block_on(async { renamer::start(&ctx, config, None).await.ok() });
        }
        Actions::Loudness {
            path,
            target,
            mode,
            no_subfolders,
            allow_clipping,
            skip_tagged,
            dry_run,
            threads,
            apply,
            no_backup,
        } => {
            let config = LoudnessConfig {
                path: path.to_owned(),
                subfolders: !*no_subfolders,
                target: *target,
                mode: *mode,
                prevent_clipping: !*allow_clipping,
                skip_tagged: *skip_tagged,
                dry_run: *dry_run,
                threads: threads.unwrap_or(0),
                apply: *apply,
                backup: !*no_backup,
            };
            let ctx = context(*dry_run);
            runtime()?.block_on(async { loudness::start(&ctx, config, None).await.ok() });
        }
        // Server mode
        Actions::Server { expose, path, browser } => {
            waxlab_ui::start_all(StartContext {
                server_mode: true,
                start_path: path.clone().map(String::from),
                expose: *expose,
                browser: *browser,
            })
            .context("Failed starting the server")?;
        }
    }
    Ok(())
}

#[derive(Parser, Debug, Clone)]
#[clap(version)]
struct Cli {
    /// What should OneTagger do
    #[clap(subcommand)]
    action: Option<Actions>,

    /// Prints the default Autotagger config and exits
    #[clap(long)]
    autotagger_config: bool,

    /// Prints the default Audio Features config and exits
    #[clap(long)]
    audiofeatures_config: bool,
}

#[derive(Subcommand, Debug, Clone)]
enum Actions {
    /// Start Autotagger in CLI mode
    Autotagger {
        /// Path to music files (overrides config)
        #[clap(short, long)]
        path: PathBuf,

        /// Specify a path to config file
        #[clap(short, long)]
        config: Option<PathBuf>,

        /// Comma separated list of platforms to use. For custom platforms use the library filename
        #[clap(short = 'P', long)]
        platforms: Option<String>,

        /// Comma separated list of tags to use
        #[clap(short, long)]
        tags: Option<String>,

        /// Use ID3v2.4 instead of IDv2.3 for MP3/AIFF files
        #[clap(long)]
        id3v24: bool,

        /// Overwrite the existing tags in the track
        #[clap(long)]
        overwrite: bool,

        /// How many threads to use for the searching & matching process
        #[clap(long)]
        threads: Option<u16>,

        /// How strict should the matching be? Use: 0 - 100, Default: 80 (%).
        #[clap(long)]
        strictness: Option<u8>,

        /// Writes a cover.jpg into the folder
        #[clap(long)]
        album_art_file: bool,

        /// Merge new genres with existing ones
        #[clap(long)]
        merge_genres: bool,

        /// Write the key tag in CAMELOT format
        #[clap(long)]
        camelot: bool,

        /// Write title tag without version (ie. remix)
        #[clap(long)]
        short_title: bool,

        /// Match the song duration as well (WARNING: very strict)
        #[clap(long)]
        match_duration: bool,

        /// If duration matching is enabled, how big the difference in durations can be (in seconds)
        #[clap(long)]
        max_duration_difference: Option<u64>,

        /// Use platform specific ID tags to get exact matches
        #[clap(long)]
        match_by_id: bool,

        /// Try to indentify the track on Shazam if title & artist tags are missing
        #[clap(long)]
        enable_shazam: bool,

        /// Always try to indentify the track on Shazam
        #[clap(long)]
        force_shazam: bool,

        /// Skip tracks that have 1T_TAGGEDDATE tag
        #[clap(long)]
        skip_tagged: bool,

        /// Try to get title & artist from filename if the tags are missing
        #[clap(long)]
        parse_filename: bool,

        /// Template for parse_filename option. Example: `%track$. %artists% - %title%`
        #[clap(long)]
        filename_template: Option<String>,

        /// Don't include subfolders
        #[clap(long)]
        no_subfolders: bool,

        /// Write only year instead of full date
        #[clap(long)]
        only_year: bool,

        /// Tag on multiple platforms instead of the default fallback mode
        #[clap(long)]
        multiplatform: bool,
    },
    /// Start Audio Features in CLI mode
    Audiofeatures {
        /// Path to music files (overrides config)
        #[clap(short, long)]
        path: PathBuf,

        /// Specify a path to config file
        #[clap(short, long)]
        config: String,

        /// Spotify Client ID
        #[clap(long)]
        client_id: String,

        /// Spotify Client Secret
        #[clap(long)]
        client_secret: String,

        /// Don't include subfolders
        #[clap(long)]
        no_subfolders: bool,
    },
    /// Authorize Spotify and cache the token
    AuthorizeSpotify {
        /// Spotify Client ID
        #[clap(long)]
        client_id: String,

        /// Spotify Client Secret
        #[clap(long)]
        client_secret: String,

        /// Run Spotify authentication callback server on `0.0.0.0`
        #[clap(long)]
        expose: bool,

        /// Don't start server, prompt for the redirected URL
        #[clap(long)]
        prompt: bool,
    },
    /// Analyze loudness (EBU R128) and write ReplayGain tags. Every folder is treated as an album
    Loudness {
        /// Path to music files
        #[clap(long, short)]
        path: PathBuf,

        /// Target loudness in LUFS (-18 = ReplayGain 2.0, -23 = EBU R128)
        #[clap(long, short, default_value_t = -18.0, allow_hyphen_values = true)]
        target: f64,

        /// Which gain to write
        #[clap(long, short, value_enum, default_value = "both")]
        mode: GainMode,

        /// Exclude subfolders
        #[clap(long)]
        no_subfolders: bool,

        /// Don't lower the gain to prevent clipping
        #[clap(long)]
        allow_clipping: bool,

        /// Skip files (or whole folders in album mode) which already have ReplayGain tags
        #[clap(long)]
        skip_tagged: bool,

        /// Only analyze, don't write tags
        #[clap(long)]
        dry_run: bool,

        /// How many files to analyze at once (default: number of CPUs)
        #[clap(long)]
        threads: Option<usize>,

        /// Change the volume of the audio itself (MP3 lossless in 1.5 dB steps, WAV, AIFF, FLAC, Opus)
        #[clap(long, value_enum, default_value = "none")]
        apply: ApplyMode,

        /// Don't copy originals into `_onetagger_backup` before changing their volume
        #[clap(long)]
        no_backup: bool,
    },
    Renamer {
        /// Path to input files
        #[clap(long, short)]
        path: PathBuf,

        /// Output directory
        #[clap(long, short)]
        output: Option<PathBuf>,

        /// New filename template
        #[clap(long, short)]
        template: String,

        /// Copy files instead of moving
        #[clap(long)]
        copy: bool,

        /// Exclude subfolders
        #[clap(long)]
        no_subfolders: bool,

        /// Don't actually affect files, only generate new names
        #[clap(long)]
        preview: bool,

        /// Overwrite files
        #[clap(long)]
        overwrite: bool,

        /// Multiple values separator
        #[clap(long, default_value = ", ")]
        separator: String,

        /// Keep original subfolders
        #[clap(long)]
        keep_subfolders: bool,
    },
    /// Start OneTagger server mode
    Server {
        /// Expose the internal servers (WARNING: Unsecure)
        #[clap(long, short)]
        expose: bool,
        /// Specify initial path to use in UI
        #[clap(long, short)]
        path: Option<String>,
        /// Open web browser
        #[clap(long, short)]
        browser: bool,
    },
}

/// For easily generating CLI -> config
macro_rules! config_option {
    ($target:expr, $t:tt) => {
        if *$t {
            $target.$t = *$t;
        }
    };
    ($target:expr, $($t:tt),+) => {
        $(config_option!($target, $t);)+
    }
}

impl Actions {
    //. Create tagger config
    pub fn get_at_config(&self) -> Result<TaggerConfig, Error> {
        match self {
            Actions::Autotagger {
                path,
                config,
                platforms,
                tags,
                id3v24,
                overwrite,
                threads,
                strictness,
                album_art_file,
                merge_genres,
                camelot,
                short_title,
                match_duration,
                max_duration_difference,
                match_by_id,
                enable_shazam,
                force_shazam,
                skip_tagged,
                parse_filename,
                filename_template,
                no_subfolders,
                only_year,
                multiplatform,
            } => {
                // Load config
                let mut config = if let Some(config_path) = config {
                    let config = serde_json::from_reader(&File::open(config_path)?)?;
                    config
                } else {
                    TaggerConfig::custom_default()
                };

                // Overrides
                config.path = Some(path.to_owned());
                if let Some(platforms) = platforms {
                    config.platforms = platforms.split(",").map(String::from).collect();
                }
                // Tags
                if let Some(tags) = tags {
                    let tags: Vec<SupportedTag> = tags
                        .split(",")
                        .filter_map(
                            |t| match serde_json::from_str(&format!("\"{}\"", t.to_case(Case::Camel))) {
                                Ok(tag) => Some(tag),
                                Err(_) => {
                                    warn!("Invalid tag: {t}");
                                    None
                                }
                            },
                        )
                        .collect();
                    config.tags = tags;
                }
                // Boolean options
                config_option!(
                    config,
                    id3v24,
                    overwrite,
                    album_art_file,
                    merge_genres,
                    camelot,
                    short_title,
                    match_duration,
                    match_by_id,
                    enable_shazam,
                    force_shazam,
                    skip_tagged,
                    parse_filename,
                    only_year,
                    multiplatform
                );
                // Remaining options
                if let Some(threads) = threads {
                    config.threads = *threads;
                }
                if let Some(strictness) = strictness {
                    if *strictness > 100 {
                        warn!("Invalid stricness!");
                    } else {
                        config.strictness = *strictness as f64 / 100.0;
                    }
                }
                if let Some(mdd) = max_duration_difference {
                    config.max_duration_difference = *mdd;
                }
                if let Some(template) = filename_template {
                    config.filename_template = Some(template.to_string());
                }
                if *no_subfolders {
                    config.include_subfolders = false;
                }
                return Ok(config);
            }
            _ => unreachable!(),
        }
    }
}
