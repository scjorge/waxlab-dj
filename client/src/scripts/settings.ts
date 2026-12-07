import { AutotaggerConfig, AutotaggerProfile } from "./autotagger";
import { EnergyTag, QuickTagCustom, QuickTagGenre, QuickTagMood } from "./quicktag";
import { FrameName, Keybind, Separators } from "./utils";
import type { StandardizeProfile } from "../logic/standardize";
import { withTitleArtistColumn } from "./qtcolumns";

/** The "Default" profile of a tool: a copy of its settings. A first run has no settings file, and
 *  the tool lists (Standardize picks from them) are never empty */
function defaultProfile<T>(config: T): { name: string; config: T } {
    return { name: 'Default', config: JSON.parse(JSON.stringify(config)) as T };
}

/** The accent colour the app ships with, stored in the settings as a hex string (palette.scss's
 *  $wl-accent) */
export const DEFAULT_PRIMARY_COLOR = '#00D2BF';

class Settings {
    path?: string;
    autoTaggerConfig: any = {};
    autoTaggerSinglePage: boolean = false;
    autoTaggerProfiles: AutotaggerProfile[] = [];
    autoTaggerProfile: string = 'Default';
    showAutoTaggerProfiles: boolean = true;
    primaryColor: string = DEFAULT_PRIMARY_COLOR;
    language: 'en' | 'pt-BR' = 'en';
    volume: number = 0.05;
    helpButton: boolean = true;
    continuePlayback: boolean = true;
    clientSidePlayer: boolean = false;
    nonNativeBrowser: boolean = false;
    playOnSeek: boolean = true;
    autoPlayNext: boolean = true;
    /// Player: stream every track instead of decoding it into memory (long tracks always stream)
    alwaysStream: boolean = false;
    jkNavigation: boolean = false;
    robustExplorer: boolean = false;
    externalAudioPlayer: boolean = false;
    devtools: boolean = false;
    /// Spotify tracks: control the Spotify app (Premium) or embedded player
    streamSpotifyPlayback: 'app' | 'embed' = 'app';
    /// Spotify Connect device id to play on (else the active one)
    streamSpotifyDevice?: string;
    /// TIDAL playback mode and preferred audio quality
    streamTidalPlayback: 'native' | 'embed' = 'native';
    streamTidalQuality: 'LOSSLESS' | 'HIGH' = 'LOSSLESS';
    /// Stream downloads folder, filename template & auto-convert
    streamDownloadDir: string = '';
    editsExportDir: string = '';
    /// Edit: the last export options (format, encoding, rate, normalize…) and what a mixdown renders
    editExport?: unknown;
    editExportTargets?: string;
    libraryRoots: string[] = [];
    libraryExcluded: string[] = [];
    libraryRootsInitialized: boolean = false;
    streamDownloadTemplate: string = '${artists} - ${title}';
    streamConvertOnDownload: boolean = false;
    streamConvertFormat: string = 'mp3_320';
    /// Side of the window for the stream player outside the Stream tab
    streamDockSide: 'left' | 'right' = 'right';
    /// Resizable / hideable side panels
    sidePanels: SidePanels = new SidePanels();
    /// The app sidebar shows only icons (ADR 004)
    sidebarCollapsed: boolean = false;

    renamer: RenamerSettings = new RenamerSettings();
    renamerProfiles: RenamerProfile[] = [defaultProfile(this.renamer)];
    renamerProfile: string = 'Default';
    quickTag: QuickTagSettings = new QuickTagSettings();
    audioFeatures: AudioFeaturesSettings = new AudioFeaturesSettings();
    loudness: LoudnessSettings = new LoudnessSettings();
    loudnessProfiles: LoudnessProfile[] = [defaultProfile(this.loudness)];
    loudnessProfile: string = 'Default';
    converter: ConverterSettings = new ConverterSettings();
    converterProfiles: ConverterProfile[] = [defaultProfile(this.converter)];
    converterProfile: string = 'Default';
    analyzer: AnalyzerSettings = new AnalyzerSettings();
    analyzerProfiles: AnalyzerProfile[] = [defaultProfile(this.analyzer)];
    analyzerProfile: string = 'Default';
    savedTracks: string[] = [];
    /// Library standardize: the profiles and the one chosen last
    standardizeProfiles: StandardizeProfile[] = [];
    standardizeProfile: string = '';


    // Read from json
    static fromJson(data: any): Settings {
        const settings: Settings = Object.assign(new Settings(), data);
        settings.renamer = Object.assign(new RenamerSettings(), data.renamer);
        settings.renamerProfiles = Array.isArray(data.renamerProfiles) ? data.renamerProfiles : [];
        if (settings.renamerProfiles.length === 0) {
            settings.renamerProfiles = [{ name: 'Default', config: JSON.parse(JSON.stringify(settings.renamer)) }];
        }
        settings.renamerProfile = data.renamerProfile || settings.renamerProfiles[0].name;

        settings.sidePanels = Object.assign(new SidePanels(), data.sidePanels);
        settings.audioFeatures = AudioFeaturesSettings.fromJson(data.audioFeatures);
        settings.quickTag = QuickTagSettings.fromJson(data.quickTag);
        settings.loudness = Object.assign(new LoudnessSettings(), data.loudness);
        settings.loudnessProfiles = Array.isArray(data.loudnessProfiles) ? data.loudnessProfiles : [];
        if (settings.loudnessProfiles.length === 0) {
            settings.loudnessProfiles = [{ name: 'Default', config: JSON.parse(JSON.stringify(settings.loudness)) }];
        }
        settings.loudnessProfile = data.loudnessProfile || settings.loudnessProfiles[0].name;

        settings.converter = Object.assign(new ConverterSettings(), data.converter);
        settings.converterProfiles = Array.isArray(data.converterProfiles) ? data.converterProfiles : [];
        if (settings.converterProfiles.length === 0) {
            settings.converterProfiles = [{ name: 'Default', config: JSON.parse(JSON.stringify(settings.converter)) }];
        }
        settings.converterProfile = data.converterProfile || settings.converterProfiles[0].name;

        settings.analyzer = Object.assign(new AnalyzerSettings(), data.analyzer);
        settings.analyzerProfiles = Array.isArray(data.analyzerProfiles) ? data.analyzerProfiles : [];
        if (settings.analyzerProfiles.length === 0) {
            settings.analyzerProfiles = [{ name: 'Default', config: JSON.parse(JSON.stringify(settings.analyzer)) }];
        }
        settings.analyzerProfile = data.analyzerProfile || settings.analyzerProfiles[0].name;
        settings.savedTracks = Array.isArray(data.savedTracks) ? data.savedTracks : [];
        settings.standardizeProfiles = Array.isArray(data.standardizeProfiles) ? data.standardizeProfiles : [];
        return settings;
    }

    /// Save new AT profile
    saveATProfile(name: string, config: AutotaggerConfig) {
        const i = this.autoTaggerProfiles.findIndex(p => p.name == name);
        if (i == -1) {
            this.autoTaggerProfiles.push({ name, config: JSON.parse(JSON.stringify(config)) });
            return;
        }
        this.autoTaggerProfiles[i] = { name, config: JSON.parse(JSON.stringify(config)) };
    }

    /// Save Renamer profile
    saveRenamerProfile(name: string, config: any) {
        const cloned = JSON.parse(JSON.stringify(config));
        delete cloned.path;
        const i = this.renamerProfiles.findIndex(p => p.name == name);
        if (i == -1) {
            this.renamerProfiles.push({ name, config: cloned });
            return;
        }
        this.renamerProfiles[i] = { name, config: cloned };
    }

    /// Save Loudness profile
    saveLoudnessProfile(name: string, config: any) {
        const cloned = JSON.parse(JSON.stringify(config));
        delete cloned.path;
        const i = this.loudnessProfiles.findIndex(p => p.name == name);
        if (i == -1) {
            this.loudnessProfiles.push({ name, config: cloned });
            return;
        }
        this.loudnessProfiles[i] = { name, config: cloned };
    }

    /// Save Converter profile
    saveConverterProfile(name: string, config: any) {
        const cloned = JSON.parse(JSON.stringify(config));
        delete cloned.path;
        const i = this.converterProfiles.findIndex(p => p.name == name);
        if (i == -1) {
            this.converterProfiles.push({ name, config: cloned });
            return;
        }
        this.converterProfiles[i] = { name, config: cloned };
    }

    /// Save Analyzer profile
    saveAnalyzerProfile(name: string, config: any) {
        const cloned = JSON.parse(JSON.stringify(config));
        delete cloned.path;
        const i = this.analyzerProfiles.findIndex(p => p.name == name);
        if (i == -1) {
            this.analyzerProfiles.push({ name, config: cloned });
            return;
        }
        this.analyzerProfiles[i] = { name, config: cloned };
    }
}

interface SidePanel {
    width: number;
    hidden: boolean;
}

class SidePanels {
    quickTagLeft: SidePanel = { width: 200, hidden: false };
    quickTagRight: SidePanel = { width: 200, hidden: false };
}

interface RenamerSavedTemplate {
    name: string;
    template: string;
}

const DEFAULT_RENAMER_TEMPLATES: RenamerSavedTemplate[] = [
    { name: 'Artist - Title', template: '%artist% - %title%' },
    { name: 'DJ (Artist - Title [BPM - Key])', template: '%artist% - %title% [%bpm% - %key%]' },
];

interface RenamerProfile {
    name: string;
    config: any;
}

interface LoudnessProfile {
    name: string;
    config: any;
}

interface ConverterProfile {
    name: string;
    config: any;
}

interface AnalyzerProfile {
    name: string;
    config: any;
}

class AnalyzerSettings {
    path?: string;
    subfolders: boolean = true;
    analyzeBpm: boolean = true;
    analyzeKey: boolean = true;
    keyFormat: 'camelot' | 'openkey' | 'standard' = 'camelot';
    overwriteBpm: boolean = false;
    overwriteKey: boolean = false;
    dryRun: boolean = false;
    roundBpm: boolean = true;
    analyzeSimilarity: boolean = true;
    forceReanalyzeSimilarity: boolean = false;
    useDiscogsEffnet: boolean = true;
    saveGenreFromModel: boolean = false;
    overwriteGenre: boolean = false;
}

class ConverterSettings {
    path?: string;
    outDir?: string;
    subfolders: boolean = true;
    keepSubfolders: boolean = false;
    format: string = 'mp3_320';
    sampleRate: number | null = null;
    channels: number | null = null;
    skipSameFormat: boolean = true;
    overwrite: boolean = false;
    copyTags: boolean = true;
    originalAction: 'keep' | 'trash' | 'delete' = 'keep';
}

class RenamerSettings {
    path?: string;
    outDir?: string;
    template?: string;
    copy: boolean = false;
    subfolders: boolean = true;
    overwrite: boolean = false;
    separator: string = ', ';
    keepSubfolders: boolean = false;
    savedTemplates: RenamerSavedTemplate[] = [...DEFAULT_RENAMER_TEMPLATES];
}

class LoudnessSettings {
    path?: string;
    subfolders: boolean = true;
    /// LUFS, -18 = ReplayGain 2.0, -23 = EBU R128
    target: number = -18;
    mode: 'track' | 'album' | 'both' = 'both';
    preventClipping: boolean = true;
    skipTagged: boolean = false;
    dryRun: boolean = false;
    /// Change the audio volume itself (destructive)
    apply: 'none' | 'track' | 'album' = 'none';
    /// Copy originals into _onetagger_backup first
    backup: boolean = true;
}

/** The Spotify app keys of the Spotify login. The section keeps its old name so saved settings
 *  still load; the Audio Features tagger it was made for is gone (Spotify shut the API down),
 *  and its old `config` is dropped on load. */
class AudioFeaturesSettings {
    spotifyClientId?: string;
    spotifyClientSecret?: string;

    static fromJson(data: any): AudioFeaturesSettings {
        const a = new AudioFeaturesSettings();
        a.spotifyClientId = data?.spotifyClientId;
        a.spotifyClientSecret = data?.spotifyClientSecret;
        return a;
    }
}


class QuickTagSettings {
    id3v24: boolean = true;
    recursive: boolean = false;
    autosave: boolean = false;
    sortDescending: boolean = false;
    sortOption: string = 'title';
    /// Thin list column widths in px (column id -> width), missing = default
    columnWidths: Record<string, number> = {};
    /// Custom order of thin list columns (column ids)
    columnOrder: string[] = [];
    /// Hidden built-in thin list columns (Title and Artist: the two-line Title / Artist shows them)
    hiddenColumns: string[] = ['title', 'artist'];
    /// The saved columns know the Title / Artist column (older settings get it once on load)
    titleArtistColumn: boolean = true;
    /// Enabled extra (tag) columns, in display order
    extraColumns: string[] = [];
    /// Favorite folders in Quick Tag file browser
    favoriteFolders: string[] = [];
    trackIndex: number = -1;
    separators: Separators = new Separators();
    noteTag: NoteTagSettings = new NoteTagSettings();
    id3CommLang?: string;
    thinTracks: boolean = true;
    /// The tag layout: the inspector on the right and the mood / genre bars under the list
    tagLayout: boolean = true;

    moods: QuickTagMood[] = [
        {mood: 'Happy', color: 'amber'},
        {mood: 'Sad', color: 'indigo'},
        {mood: 'Bright', color: 'green'},
        {mood: 'Dark', color: 'deep-purple'},
        {mood: 'Angry', color: 'red'},
        {mood: 'Chill', color: 'teal'},
        {mood: 'Lovely', color: 'pink'},
        {mood: 'Powerful', color: 'light-blue'},
        {mood: 'Sexy', color: 'purple'}
    ];
    moodTag: FrameName = new FrameName('TMOO', 'MOOD', 'iTunes:MOOD');

    energyTag: EnergyTag = new EnergyTag();
    energyKeys: (Keybind | undefined)[] = [undefined, undefined, undefined, undefined, undefined];

    genres: QuickTagGenre[] = [
        {genre: '2-step', subgenres: []},
        {genre: 'Acid', subgenres: []},
        {genre: 'Breakbeat', subgenres: []},
        {genre: 'Disco', subgenres: []},
        {genre: 'Drum & Bass', subgenres: []},
        {genre: 'Electro', subgenres: ['House', 'Dubstep', 'EDM']},
        {genre: 'Funk', subgenres: []},
        {genre: 'Hardcore', subgenres: []},
        {genre: 'Hiphop', subgenres: []},
        {genre: 'House', subgenres: []},
        {genre: 'Industrial', subgenres: []},
        {genre: 'Jungle', subgenres: []},
        {genre: 'Latin', subgenres: []},
        {genre: 'Minimal', subgenres: []},
        {genre: 'Nu-Disco', subgenres: []},
        {genre: 'Pop', subgenres: []},
        {genre: 'Reggae', subgenres: []},
        {genre: 'Rock', subgenres: []},
        {genre: 'Techno', subgenres: []},
        {genre: 'Trance', subgenres: []},
    ];

    custom: QuickTagCustom[] = [
        {
            name: 'Vibe',
            tag: new FrameName('COMM', 'COMMENT', '©cmt'),
            values: [
                {val: 'Afro'},
                {val: 'Asian'},
                {val: 'Arabic'},
                {val: 'Classic'},
                {val: 'Dirty'},
                {val: 'Etnic'},
                {val: 'Funky'},
                {val: 'Gangsta'},
                {val: 'Glitchy'},
                {val: 'Melodic'},
                {val: 'Sensual'},
                {val: 'Soulful'},
            ],
        }, {
            name: 'Situation',
            tag: new FrameName('COMM', 'COMMENT', '©cmt'),
            values: [
                {val: 'Start'},
                {val: 'Build'},
                {val: 'Peak'},
                {val: 'Sustain'},
                {val: 'Release'},
            ]
        }, {
            name: 'Instruments',
            tag: new FrameName('COMM', 'COMMENT', '©cmt'),
            values: [
                {val: 'Vocals'},
                {val: 'Bass Heavy'},
                {val: 'Congas'},
                {val: 'Guitar'},
                {val: 'Horns'},
                {val: 'Organ'},
                {val: 'Piano'},
                {val: 'Strings'},
                {val: 'Sax'},
            ]
        }
    ]

    // Custom subgenre tag
    subgenreTag?: FrameName;

    // Manually load from JSON to restore classes
    static fromJson(data: any): QuickTagSettings {
        const qt: QuickTagSettings = Object.assign(new QuickTagSettings(), data);
        withTitleArtistColumn(qt, Boolean(data.titleArtistColumn));
        qt.titleArtistColumn = true;
        qt.noteTag = NoteTagSettings.fromJson(data.noteTag);
        qt.moodTag = FrameName.fromJson(data.moodTag);
        qt.energyTag = EnergyTag.fromJson(data.energyTag);
        qt.energyKeys = data.energyKeys.map((d: any) => Keybind.fromJson(d));
        qt.genres = qt.genres.map((g) => {
            if (g.keybind) {
                g.keybind = Keybind.fromJson(g.keybind);
            }
            return g;
        });
        qt.custom = qt.custom.map((c) => {
            c.tag = FrameName.fromJson(c.tag);
            c.values = c.values.map((v) => {
                if (v.keybind) {
                    v.keybind = Keybind.fromJson(v.keybind)
                }
                return v;
            });
            return c;
        });
        qt.subgenreTag = qt.subgenreTag ? FrameName.fromJson(data.subgenreTag) : undefined;
        return qt;
    }
}

class NoteTagSettings {
    tag: FrameName = new FrameName('COMM', 'COMMENT', '©cmt');
    keybind?: Keybind

    static fromJson(data: any): NoteTagSettings {
        const nt = new NoteTagSettings();
        nt.tag = FrameName.fromJson(data.tag);
        nt.keybind = Keybind.fromJson(data.keybind);
        return nt;
    }
}

export type { SidePanel };
export { Settings, QuickTagSettings };