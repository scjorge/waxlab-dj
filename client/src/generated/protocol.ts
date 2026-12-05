// Generated from the Rust types by `waxlab-ui` (handlers::bindings, ts-rs). Do not edit:
// run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` after changing a message.

/** Every message the client can send */
export type ClientAction = ExplorerAction;

/** Every message the server can send */
export type ServerEvent = CommonEvent | ExplorerEvent | TransferEvent | ConverterEvent | RenamerEvent | LoudnessEvent | RepairEvent | AnalyzerEvent | ScanEvent | StemsEvent | PlayerEvent | AutotagEvent | SystemEvent | PlaylistEvent | EditEvent | LibraryEvent | StreamEvent | TagsEvent;

export type AnalyzerEvent = { "action": "analyzerStart", files: number, } | { "action": "analyzerProgress", status: AnalyzerFileResult, } | { "action": "analyzerDone", stopped: boolean, disconnected: boolean, };

export type AnalyzerFileResult = { path: string, state: string, bpm: number | null, key: string | null, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, detectedGenre: string | null, similarityStatus: string | null, trackId: string | null, error: string | null, };

export type AudioFileFormat = "flac" | "aiff" | "mp3" | "mp4" | "wav" | "ogg";

export type AudioInfo = { durationMs: number | null, mime: string | null, };

export type AutotagEvent = { "action": "loadPlatforms", platforms: Array<AutotaggerPlatformInfo>, } | { "action": "configCallback", platform: string, response: ConfigCallbackResponse, } | { "action": "startTagging", files: number, type: string, } | { "action": "taggingProgress", status: TaggingStatusWrap, } | { "action": "taggingDone", path: string | null, data: TaggerFinishedData | null, } | { "action": "spotifyAuthorized", value: boolean, } | { "action": "repoManifest", manifest: JsonValue, } | { "action": "installPlatform", status: Status, error?: string, };

export type AutotaggerPlatformInfo = { builtIn: boolean, platform: PlatformInfo, 
/**
 * Encoded for UI
 */
icon: string, requiresAuth: boolean, supportedTags: Array<SupportedTag>, };

export type BeatGridNonTerminalMarker = { positionSec: number, beatsTillNext: number, };

export type BeatGridTerminalMarker = { positionSec: number, bpm: number, };

export type CollectionKind = "liked" | "playlist" | "album" | "artist";

export type CommonEvent = { "action": "error", message: string, } | { "action": "notify", message: string, };

export type ConfigCallbackResponse = { "type": "updateConfig", config: JsonValue, } | { "type": "error", error: string, } | { "type": "empty" };

export type ConflictPolicy = "rename" | "skipIdentical" | "overwrite";

export type ConvertState = "done" | "skipped" | "failed";

export type ConvertStatus = { path: string, outputPath?: string, state: ConvertState, error?: string, };

export type ConverterEvent = { "action": "convertAudioDone", status: Status, outputPath?: string, error?: string, } | { "action": "converterStart", files: number, } | { "action": "converterProgress", status: ConvertStatus, } | { "action": "converterDone", stopped: boolean, };

export type CoverType = "CoverFront" | "CoverBack" | "Other" | "Artist" | "Icon" | "OtherIcon" | "Leaflet" | "Media" | "LeadArtist" | "Conductor" | "Band" | "Composer" | "Lyricist" | "RecordingLocation" | "DuringRecording" | "DuringPerformance" | "ScreenCapture" | "BrightFish" | "Illustration" | "BandLogo" | "PublisherLogo" | "Undefined";

export type Device = { id: string, name: string, 
/**
 * Computer, Smartphone, Speaker, ...
 */
kind: string, active: boolean, };

export type DirectoryEntry = { children?: Array<DirectoryEntry>, path: string, };

export type DiscoveryClustersResponse = { clusters: Array<VibeCluster>, totalIndexed: number, modelName: string, modelVersion: string, };

export type DiscoveryJourneyAlternativesResponse = { alternatives: Array<JourneyAlternative>, };

export type DiscoveryJourneyResponse = { steps: Array<JourneyStep>, 
/**
 * Locked slots that couldn't be honoured (shown to the user)
 */
warnings: Array<JourneyWarning>, modelName: string, modelVersion: string, };

export type DiscoveryMapResponse = { points: Array<GalaxyPoint>, totalIndexed: number, modelName: string, modelVersion: string, };

export type DiscoveryResponse = { seedCount: number, negativeCount: number, avgBpm: number | null, topKeys: Array<string>, results: Array<DiscoveryTrackResult>, totalIndexed: number, modelName: string, modelVersion: string, };

export type DiscoveryTrackResult = { trackId: string, path: string, filename: string, artist: string, title: string, genre: string, bpm: number | null, key: string | null, energy: number | null, durationSec: number, sonicSimilarity: number, bpmScore: number, keyScore: number, energyScore: number, score: number, matchReasons: Array<string>, detectedStyles: Array<string>, inPlaylistsCount: number, available: boolean, };

export type DocParameter = { "type": "number", name: string, required: boolean, } | { "type": "string", name: string, required: boolean, };

export type DocSymbolType = "variable" | "property" | "function";

export type DuplicatePath = { path: string, trackId: string, };

export type DurationUpdate = { path: string, durationSec: number, };

export type EditEvent = { "action": "editFilePicked", path: string | null, } | { "action": "editLoaded", path: string, meta: QuickTagFile | null, } | { "action": "editKeyAnalyzed", clipId: string, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, error: string | null, } | { "action": "editExportDone" } & EditOutcome | { "action": "editMixdownDone" } & EditOutcome | { "action": "editProjectsList", projects: Array<EditProjectSummary>, } | { "action": "editProjectLoaded", project: JsonValue, } | { "action": "editProjectSaved", id: string, updatedAt: number, } | { "action": "editAudioImported", originalPath: string, path: string, };

export type EditOutcome = { "status": "ok", outputPath: string, } | { "status": "error", error: string, };

export type EditProjectSummary = { id: string, name: string, copyAudio: boolean, createdAt: number, updatedAt: number, trackCount: number, clipCount: number, };

export type ExplorerAction = { "action": "deleteFiles", paths: Array<string>, } | { "action": "explorerList", path?: string | null, showHidden?: boolean | null, paneId?: string | null, } | { "action": "explorerCopy", sources: Array<string>, destDir: string, paneId?: string | null, 
/**
 * Old clients: true = overwrite, false = keep both
 */
overwrite?: boolean | null, conflictPolicy?: ConflictPolicy | null, verifyChecksum?: boolean | null, sanitizeFatNames?: boolean | null, } | { "action": "explorerMove", sources: Array<string>, destDir: string, paneId?: string | null, 
/**
 * Old clients: true = overwrite, false = keep both
 */
overwrite?: boolean | null, conflictPolicy?: ConflictPolicy | null, verifyChecksum?: boolean | null, sanitizeFatNames?: boolean | null, } | { "action": "explorerDelete", paths: Array<string>, permanent?: boolean | null, paneId?: string | null, } | { "action": "explorerRename", path: string, newName: string, paneId?: string | null, } | { "action": "explorerMkdir", parent: string, name: string, paneId?: string | null, } | { "action": "explorerDuplicate", sources: Array<string>, paneId?: string | null, 
/**
 * Old clients: true = overwrite, false = keep both
 */
overwrite?: boolean | null, conflictPolicy?: ConflictPolicy | null, verifyChecksum?: boolean | null, sanitizeFatNames?: boolean | null, } | { "action": "explorerReveal", path: string, };

export type ExplorerEntry = { path: string, filename: string, dir: boolean, playlist: boolean, isAudio: boolean, ext: string, size: number, mtimeSec: number, readonly: boolean, };

export type ExplorerEvent = { "action": "explorerList", paneId: string | null, path: string, entries: Array<ExplorerEntry>, } | { "action": "explorerList", paneId: string | null, path: string | null, error: string, } | { "action": "explorerOpDone", op: ExplorerOp, paneId: string | null, pairs?: Array<[string, string]>, createdPath?: string, };

export type ExplorerOp = "rename" | "mkdir";

export type ExternalStorage = { name: string, path: string, fsType: string, readOnly: boolean, totalBytes: number, freeBytes: number, };

export type False = false;

export type FolderEntry = { path: string, filename: string, dir: boolean, playlist: boolean, };

export type FrameName = { id3: string, vorbis: string, mp4: string, };

export type FullDocs = { variables: Array<SymbolDoc>, properties: Array<SymbolDoc>, functions: Array<SymbolDoc>, };

export type GalaxyPoint = { trackId: string, path: string, title: string, artist: string, genre: string, bpm: number | null, key: string | null, energy: number | null, similarity: number | null, x: number, y: number, };

export type HotCuePoint = { index: number, positionMs: number, color: string, name: string, };

export type ID3Binary = { comments: Array<ID3Comment>, unsync_lyrics: Array<ID3Comment>, popularimeter: ID3Popularimeter | null, };

export type ID3Comment = { lang: string, description: string, text: string, };

export type ID3Popularimeter = { email: string, rating: number, counter: number, };

export type InitInfo = { version: string, os: string, arch: string, customPlatformCompat: number, startContext: JsonValue, renamerDocs: FullDocs, commit: string, workDir: string, dataDir: string, systemDirs: SystemDirs, };

export type JobStatus = "queued" | "scanning" | "running" | "deletingSource" | "paused" | "interrupted" | "completed" | "completedWithErrors" | "failed" | "cancelled";

export type JourneyAlternative = { track: DiscoveryTrackResult, prevBpmDelta: number | null, prevKeyRelation: string, prevSonic: number, nextBpmDelta: number | null, nextKeyRelation: string, nextSonic: number, transitionScore: number, };

export type JourneyStep = { stepIndex: number, track: DiscoveryTrackResult, bpmDelta: number | null, keyRelation: string, transitionScore: number, };

export type JourneyWarning = { 
/**
 * Locked slot index (1-based position in the journey)
 */
index: number, path: string, 
/**
 * "duplicate" | "noEmbedding" | "notFound" | "outOfRange"
 */
reason: string, };

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

export type LibraryDashboardStats = { totalTracks: number, availableCount: number, missingCount: number, analyzedCount: number, totalSizeBytes: number, totalDurationSec: number, missingGenreCount: number, missingBpmCount: number, missingKeyCount: number, duplicateHashCount: number, losslessCount: number, mp3Count: number, aacCount: number, otherFormatCount: number, formats: Array<LibraryStatBucket>, genres: Array<LibraryStatBucket>, bpmBuckets: Array<LibraryStatBucket>, topKeys: Array<LibraryStatBucket>, };

export type LibraryEvent = { "action": "similarityResults", ok: boolean, data?: SimilarityResponse, error?: string, } | { "action": "similarityTrackScores", ok: boolean, data?: TrackScoresResponse, error?: string, } | { "action": "discoveryResults", ok: boolean, data?: DiscoveryResponse, error?: string, } | { "action": "discoveryJourneyResults", ok: boolean, data?: DiscoveryJourneyResponse, error?: string, } | { "action": "discoveryMapResults", ok: boolean, data?: DiscoveryMapResponse, error?: string, } | { "action": "discoveryJourneyAlternativesResults", ok: boolean, data?: DiscoveryJourneyAlternativesResponse, error?: string, } | { "action": "discoveryClustersResults", ok: boolean, data?: DiscoveryClustersResponse, error?: string, } | { "action": "discoveryTrackSearchResults", ok: boolean, data?: Array<TrackSummary>, error?: string, } | { "action": "similarityStats", ok: boolean, stats?: SimilarityStats, error?: string, } | { "action": "libraryAnalyzedPaths", ok: boolean, paths?: Array<string>, error?: string, } | { "action": "libraryDashboard", ok: boolean, data?: LibraryDashboardStats, error?: string, } | { "action": "libraryTracksResults", ok: boolean, data?: LibraryTracksResponse, error?: string, } | { "action": "similarityPurged", ok: boolean, purged?: number, stats?: SimilarityStats, error?: string, } | { "action": "similarityRoots", autoUpdated: number, roots: Array<LibraryRootInfo>, missingSamples: Array<string>, } | { "action": "similarityRootRelinked", updated: number, roots: Array<LibraryRootInfo>, missingSamples: Array<string>, } | { "action": "similarityMissingRelocated", updated: number, roots: Array<LibraryRootInfo>, missingSamples: Array<string>, } | { "action": "libraryConfigSynced", ok: boolean, } | { "action": "libraryDuplicatePaths", items: Array<DuplicatePath>, } | { "action": "libraryDurationsUpdated", updates: Array<DurationUpdate>, } | { "action": "libraryScanProgress" } & ScanProgress | { "action": "libraryScanDone" } & ScanDone;

export type LibraryRootInfo = { rootId: string, volumeUuid: string, label: string, lastMountPath: string, kind: string, trackCount: number, missingCount: number, mounted: boolean, };

export type LibraryStatBucket = { label: string, count: number, percent: number, };

export type LibraryTrackItem = { trackId: string, path: string, filename: string, artist: string, title: string, album: string, genre: string, year: number | null, bpm: number | null, key: string | null, energy: number | null, mood: string, comments: string, rating: number | null, fileSize: number, durationSec: number, analyzed: boolean, available: boolean, };

export type LibraryTracksResponse = { tracks: Array<LibraryTrackItem>, totalCount: number, analyzedCount: number, };

export type LoudnessEvent = { "action": "loudnessStart", files: number, } | { "action": "loudnessProgress", status: LoudnessStatus, } | { "action": "loudnessDone", path: string, };

export type LoudnessStatus = { track: TrackLoudness, 
/**
 * 0.0 - 1.0
 */
progress: number, };

export type Lyrics = { 
/**
 * Double vec for paragraph separation
 */
paragraphs: Array<Array<LyricsLine>>, language: string, };

export type LyricsLine = { text: string, start: { secs: number, nanos: number } | null, end: { secs: number, nanos: number } | null, 
/**
 * Optional
 */
parts: Array<LyricsLinePart>, };

export type LyricsLinePart = { text: string, start: { secs: number, nanos: number } | null, end: { secs: number, nanos: number } | null, };

export type MatchOutcome = { matches: Array<TrackMatch>, } | { error: string, };

export type MatchReason = "isrc" | "name";

export type Platform = "spotify" | "tidal" | "youtube" | "soundcloud" | "bandcamp";

export type PlatformCustomOption = { id: string, label: string, tooltip: string | null, value: PlatformCustomOptionValue, };

export type PlatformCustomOptionValue = { "type": "boolean", value: boolean, } | { "type": "number", min: number, max: number, step: number, value: number, } | { "type": "string", value: string, hidden: boolean | null, } | { "type": "tag", value: FrameName, } | { "type": "option", values: Array<string>, value: string, } | { "type": "button" };

export type PlatformCustomOptions = { options: Array<PlatformCustomOption>, };

export type PlatformInfo = { 
/**
 * Should be unique
 */
id: string, 
/**
 * Shown in UI
 */
name: string, 
/**
 * Shown only in UI, can use HTML
 */
description: string, 
/**
 * Version of this platform (use SemVer)
 */
version: string, 
/**
 * Max amounts of threads this tagger can use (use 0 for any user defined amount)
 */
maxThreads: number, 
/**
 * For showing custom options in UI
 */
customOptions: PlatformCustomOptions, 
/**
 * Which fields does this platform support
 */
supportedTags: Array<SupportedTag>, 
/**
 * Does this platform require authentication
 */
requiresAuth: boolean, };

export type PlatformStatus = { platform: Platform, clientId: string, hasSecret: boolean, hasApiKey: boolean, connected: boolean, user: string | null, redirectUri: string, loginPending: boolean, userCode: string | null, 
/**
 * Error of the last login attempt
 */
loginError: string | null, 
/**
 * Why the platform got disconnected
 */
lastError: string | null, };

export type PlaybackInfo = { trackId: string, audioQuality: string, mimeType: string | null, codecs: string | null, encryptionType: string | null, urls: Array<string>, };

export type PlayerEvent = { "action": "playerLoad", title: string | null, artists: Array<string>, duration: number, } | { "action": "playerSync", playing: boolean, } | { "action": "waveformWave", wave: number, } | { "action": "waveformDone" };

export type PlayerState = { playing: boolean, 
/**
 * ms
 */
position: number, track: StreamTrack | null, device: string | null, deviceId: string | null, volume: number | null, devices: Array<Device> | null, };

export type PlaylistEvent = { "action": "playlistTree", nodes: Array<PlaylistNode>, } | { "action": "playlistNodeCreated", node: PlaylistNode, nodes: Array<PlaylistNode>, } | { "action": "playlistNodeUpdated", node: PlaylistNode, nodes: Array<PlaylistNode>, } | { "action": "playlistNodeDeleted", nodeId: string, nodes: Array<PlaylistNode>, } | { "action": "playlistTracks", nodeId: string, tracks: Array<PlaylistTrackItem>, } | { "action": "playlistTracksAdded", playlistId: string, added: number, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsRemoved", playlistId: string, removed: number, tracks: Array<PlaylistTrackItem>, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsDuplicated", playlistId: string, newItemIds: Array<string>, tracks: Array<PlaylistTrackItem>, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsReordered", playlistId: string, tracks: Array<PlaylistTrackItem>, } | { "action": "playlistM3uExported", count: number, } | { "action": "playlistM3uImported", node: PlaylistNode, count: number, nodes: Array<PlaylistNode>, };

export type PlaylistNode = { nodeId: string, parentId: string | null, kind: string, name: string, sortOrder: number, color: string, icon: string, smartRulesJson: string, smartLimit: number | null, smartSort: string, itemCount: number | null, createdAt: number, updatedAt: number, };

export type PlaylistTrackItem = { itemId: string, playlistId: string, position: number, trackId: string, path: string, filename: string, artist: string, title: string, album: string, genre: string, bpm: number | null, key: string | null, energy: number | null, rating: number | null, mood: string, comments: string, durationSec: number, available: boolean, analyzed: boolean, addedAt: number, };

export type QuickTagData = { files: Array<QuickTagFile>, failed: Array<QuickTagFailed>, };

export type QuickTagFailed = { path: string, error: string, };

export type QuickTagFile = { path: string, format: AudioFileFormat, title: string, artists: Array<string>, genres: Array<string>, bpm: number | null, rating: number, tags: { [key in string]: Array<string> }, year: number | null, key: string | null, duration: number | null, bitrate: number | null, sampleRate: number | null, bitDepth: number | null, channels: number | null, fileSize: number | null, modifiedAt: number | null, };

export type RenameOutcome = { from: string, to: string, state: RenameState, error: string | null, };

export type RenameState = "done" | "skipped" | "failed";

export type RenamerEvent = { "action": "renamerSyntaxHighlight", html: string, } | { "action": "renamerAutocomplete", suggestions: Array<SymbolDoc>, offset: number, } | { "action": "renamerPreview", files: Array<[string, string]>, } | { "action": "renamerLoading", loaded: number, } | { "action": "renamerStart", files: number, } | { "action": "renamerProgress", done: number, total: number, outcome: RenameOutcome, } | { "action": "renamerDone", stopped?: boolean, error?: string, results: Array<RenameOutcome>, };

export type RepairEvent = { "action": "repairStart", files: number, dryRun: boolean, } | { "action": "repairProgressBatch", okDelta: number, items: Array<RepairFileResult>, } | { "action": "repairDone", stopped: boolean, fixedCount: number, };

export type RepairFileResult = { path: string, 
/**
 * "ok" | "needs_fix" | "fixed" | "failed"
 */
state: string, issues: Array<string>, actions: Array<string>, error: string | null, };

export type SavedLoopPoint = { index: number, startMs: number, endMs: number, color: string, locked: boolean, name: string, };

export type ScanDone = { ok: True, cancelled: boolean, added: number, updated: number, data: LibraryTracksResponse, } | { ok: False, error: string, };

export type ScanEvent = { "action": "analyzerScanning", filesFound: number, currentDir: string, } | { "action": "repairScanning", filesFound: number, currentDir: string, };

export type ScanProgress = { stage: ScanStage, folder: string, currentSubdir: string, folderIndex: number, totalFolders: number, dirsScanned: number, loaded: number, total: number, added: number, };

export type ScanStage = "scanning" | "indexing";

export type SearchResults = { tracks: Array<StreamTrack>, albums: Array<StreamCollection>, artists: Array<StreamCollection>, playlists: Array<StreamCollection>, 
/**
 * Cursor for more tracks (`search_more`)
 */
next: string | null, };

export type SeratoAutotags = { bpm: number | null, autoGainDb: number | null, gainDb: number | null, };

export type SeratoBeatGrid = { nonTerminal: Array<BeatGridNonTerminalMarker>, terminal: BeatGridTerminalMarker, };

export type SimilarTrackResult = { trackId: string, path: string, filename: string, artist: string, title: string, genre: string, bpm: number | null, key: string | null, energy: number | null, durationSec: number, sonicSimilarity: number, djCompatibility: number, score: number, matchReasons: Array<string>, available: boolean, };

export type SimilarityResponse = { source: TrackSummary, results: Array<SimilarTrackResult>, totalIndexed: number, modelName: string, modelVersion: string, };

export type SimilarityStats = { totalTracks: number, totalFiles: number, analyzedEmbeddings: number, missingFiles: number, modelName: string, modelVersion: string, embeddingDim: number, dbPath: string, };

export type Status = "ok" | "error";

export type StemFileOutput = { name: string, path: string, };

export type StemModelInfo = { id: string, name: string, category: string, description: string, filename: string, bytes: number, stems: Array<string>, downloaded: boolean, };

export type StemsEvent = { "action": "stemsModels", models: Array<StemModelInfo>, } | { "action": "stemsCacheResult", path: string, modelId: string, ready: boolean, stems: Array<StemFileOutput>, } | { "action": "stemsStart", jobId: string, path: string, modelId: string, context: string | null, clipId: string | null, } | { "action": "stemsProgress", jobId: string, context: string | null, clipId: string | null, stage: string, progress: number, downloadedBytes: number, totalBytes: number, } | { "action": "stemsDone", jobId: string, path: string, modelId: string, context: string | null, clipId: string | null, stems: Array<StemFileOutput>, } | { "action": "stemsError", jobId: string, context: string | null, clipId: string | null, cancelled: boolean, error: string, };

export type StreamCollection = { platform: Platform, kind: CollectionKind, id: string, name: string, subtitle: string | null, art: string | null, count: number | null, url: string | null, 
/**
 * Tracks can't be read (eg. Spotify playlists of other users)
 */
locked: boolean, };

export type StreamEvent = { "action": "streamError", platform: Platform, context: string, message: string, needsLogin: boolean, trackId?: string, } | { "action": "streamStatus", platforms: Array<PlatformStatus>, } | { "action": "streamLoginUrl", platform: Platform, url: string, userCode: string | null, } | { "action": "streamLibrary", platform: Platform, collections: Array<StreamCollection>, } | { "action": "streamTracks", platform: Platform, kind: CollectionKind, id: string, append: boolean, page: TrackPage, } | { "action": "streamArtist", platform: Platform, id: string, albums: Array<StreamCollection>, } | { "action": "streamLink", platform: Platform, target: Platform, } & ({ track: StreamTrack, } | { collection: StreamCollection, }) | { "action": "streamSearch", platform: Platform, query: string, append: boolean, results: SearchResults, } | { "action": "streamMatch", platform: Platform, id: string, isrc: string | null, results: { [key in string]: MatchOutcome }, } | { "action": "streamPlayer", platform: Platform, state: PlayerState, } | { "action": "streamTidalPlay", platform: Platform, trackId: string, playback: PlaybackInfo, } | { "action": "streamAudioPlay", platform: Platform, trackId: string, url: string, } | { "action": "streamDownload", platform: Platform, trackId: string, path: string, dir: string, } | { "action": "streamDownloadedKeys", keys: Array<string>, } | { "action": "ytdlpVersion", version: string | null, } | { "action": "ytdlpUpdateResult", ok: boolean, version?: string, error?: string, };

export type StreamTrack = { platform: Platform, id: string, title: string, artists: Array<string>, album: string | null, 
/**
 * To open the album the track is on
 */
albumId: string | null, 
/**
 * ms
 */
duration: number | null, isrc: string | null, url: string, art: string | null, explicit: boolean, };

export type SupportedTag = "title" | "artist" | "album" | "key" | "genre" | "style" | "releaseDate" | "publishDate" | "albumArt" | "otherTags" | "catalogNumber" | "trackId" | "releaseId" | "version" | "duration" | "albumArtist" | "remixer" | "trackNumber" | "trackTotal" | "discNumber" | "mood" | "syncedLyrics" | "unsyncedLyrics" | "label" | "explicit" | "metaTags" | "bpm" | "url" | "isrc";

export type SymbolDoc = { name: string, 
/**
 * In markdown format
 */
doc: string, kind: DocSymbolType, parameters: Array<DocParameter>, };

export type SyncBatch = { jobId: string, op: TransferOp, pairs: Array<[string, string]>, deleted: Array<string>, finished: boolean, };

export type SystemDirs = { music: string | null, downloads: string | null, documents: string | null, desktop: string | null, defaultStreamDir: string | null, defaultEditsDir: string | null, };

export type SystemEvent = { "action": "browse", path: string, context: string | null, } | { "action": "loadSettings", settings: JsonValue, } | { "action": "defaultCustomPlatformSettings", custom: JsonValue, } | { "action": "log", log: string, } | { "action": "init" } & InitInfo | { "action": "folderBrowser", entry: DirectoryEntry, base: boolean, path: string, } | { "action": "externalStorages", storages: Array<ExternalStorage>, } | { "action": "imageFileRead", path: string, data: string | null, error: string | null, } | { "action": "appUpdateStatus", status: string, message?: string, };

export type TagEditorFile = { tags: { [key in string]: string }, filename: string, format: AudioFileFormat, path: string, images: Array<TagEditorImage>, id3: ID3Binary | null, };

export type TagEditorImage = { mime: string, data: string, kind: CoverType, description: string, width: number, height: number, };

export type TaggerFinishedData = { failedFile: string, successFile: string, };

export type TaggingState = "ok" | "error" | "skipped";

export type TaggingStatus = { status: TaggingState, path: string, message: string | null, accuracy: number | null, usedShazam: boolean, releaseId: string | null, reason: MatchReason | null, };

export type TaggingStatusWrap = { status: TaggingStatus, platform: string, progress: number, };

export type TagsEvent = { "action": "quickTagCoveredByParent", parentPath: string, childPath: string, } | { "action": "quickTagLoad", path: string, data: QuickTagData, jobId?: string, loaded?: number, total?: number, } | { "action": "quickTagLoadStart", jobId: string, path: string, total: number, } | { "action": "quickTagLoadChunk", jobId: string, path: string, data: QuickTagData, loaded: number, total: number, } | { "action": "quickTagLoadScanning", jobId: string, path: string, } | { "action": "quickTagLoadDone", jobId: string, path: string, total: number, cancelled: boolean, disconnected?: boolean, } | { "action": "quickTagTrackLoaded", file: QuickTagFile, } | { "action": "quickTagSaved", path: string, file: QuickTagFile, } | { "action": "quickTagSaveError", path: string, message: string, } | { "action": "quickTagFolder", files: Array<FolderEntry>, path: string, } | { "action": "tagEditorFolder", files: Array<FolderEntry>, path: string, recursive: boolean, } | { "action": "tagEditorLoad", data: TagEditorFile, } | { "action": "trackMetadataUpdated", path: string, file: QuickTagFile, } | { "action": "tagEditorSave" } | { "action": "manualTagInfo", usedShazam: boolean, shazamEnabled: boolean, forceShazam: boolean, shazamError: string | null, title: string | null, artists: Array<string>, } | { "action": "manualTag", platform: string, } & ({ "status": "ok", matches: Array<TrackMatch>, } | { "status": "error", error: string, }) | { "action": "manualTagDone" } | { "action": "manualTagApplied", status: Status, error?: string, } | { "action": "trackCuesLoaded", path: string, ok: boolean, data?: TrackCueData, error?: string, } | { "action": "trackCuesSaved", path: string, ok: boolean, error?: string, };

export type Track = { 
/**
 * Use platform id
 */
platform: string, 
/**
 * Short title
 */
title: string, version: string | null, artists: Array<string>, album_artists: Array<string>, album: string | null, key: string | null, bpm: number | null, genres: Array<string>, styles: Array<string>, art: string | null, url: string, label: string | null, catalog_number: string | null, 
/**
 * Tag name, Value
 */
other: Array<[FrameName, Array<string>]>, track_id: string | null, release_id: string | null, duration: { secs: number, nanos: number }, remixers: Array<string>, track_number: TrackNumber | null, track_total: number | null, disc_number: number | null, isrc: string | null, mood: string | null, 
/**
 * None = unknown
 */
explicit: boolean | null, lyrics: Lyrics | null, release_year: number | null, release_date: string | null, publish_year: number | null, publish_date: string | null, 
/**
 * URL to cover thumbnail
 */
thumbnail: string | null, 
/**
 * Custom fields for passing into extend_track
 */
custom: { [key in string]: string }, };

export type TrackCueData = { mainCueMs: number | null, hotCues: Array<HotCuePoint>, hasEmbedded: boolean, hasCueTags: boolean, savedLoops: Array<SavedLoopPoint> | null, trackColor: string | null, bpmLock: boolean | null, beatgrid: SeratoBeatGrid | null, autotags: SeratoAutotags | null, };

export type TrackLoudness = { path: string, folder: string, state: TrackState, error: string | null, 
/**
 * Integrated loudness in LUFS
 */
loudness: number | null, 
/**
 * Loudness range in LU
 */
range: number | null, 
/**
 * Sample peak (linear, 1.0 = 0 dBFS)
 */
peak: number | null, 
/**
 * True peak in dBTP
 */
truePeak: number | null, 
/**
 * Gains in dB
 */
trackGain: number | null, albumGain: number | null, albumLoudness: number | null, 
/**
 * Gain applied to the audio data in dB
 */
appliedGain: number | null, };

export type TrackMatch = { accuracy: number, track: Track, reason: MatchReason, };

export type TrackNumber = number | string;

export type TrackPage = { tracks: Array<StreamTrack>, next: string | null, total: number | null, };

export type TrackScoreEntry = { sonic: number, dj: number, };

export type TrackScoresResponse = { sourcePath: string, sourceTrackId: string | null, sourceAnalyzed: boolean, modelName: string, modelVersion: string, scores: { [key in string]: TrackScoreEntry }, };

export type TrackState = "analyzed" | "written" | "skipped" | "failed";

export type TrackSummary = { trackId: string, path: string, filename: string, artist: string, title: string, genre: string, bpm: number | null, key: string | null, energy: number | null, durationSec: number, };

export type TransferEvent = { "action": "transferSnapshot", jobs: Array<TransferJobSummary>, } | { "action": "transferJobUpdated", job: TransferJobSummary, } | { "action": "transferBatchSynced", batch: SyncBatch, } | { "action": "transferJobRemoved", jobId: string, };

export type TransferItemError = { path: string, message: string, };

export type TransferJobOptions = { conflictPolicy: ConflictPolicy, verifyChecksum: boolean, sanitizeFatNames: boolean, };

export type TransferJobSummary = { jobId: string, op: TransferOp, status: JobStatus, sources: Array<string>, destDir: string, destLabel: string, paneId: string | null, options: TransferJobOptions, totalFiles: number, doneFiles: number, skippedFiles: number, failedFiles: number, totalBytes: number, doneBytes: number, speedBps: number, etaSec: number | null, currentFile: string | null, currentFileBytes: number, currentFileTotalBytes: number, errorMessage: string | null, warnings: Array<string>, recentErrors: Array<TransferItemError>, createdAt: number, updatedAt: number, startedAt: number | null, finishedAt: number | null, uiSynced: boolean, canResume: boolean, missingVolume: string | null, };

export type TransferOp = "copy" | "move" | "duplicate" | "delete" | "deletePermanent";

export type True = true;

export type VibeCluster = { clusterId: number, label: string, trackCount: number, avgBpm: number | null, avgEnergy: number | null, topGenres: Array<string>, topKeys: Array<string>, tracks: Array<DiscoveryTrackResult>, };
