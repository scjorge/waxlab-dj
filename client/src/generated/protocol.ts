// Generated from the Rust types by `waxlab-ui` (handlers::bindings, ts-rs). Do not edit:
// run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` after changing a message.

/** Every message the client can send */
export type ClientAction = ExplorerAction;

/** Every message the server can send */
export type ServerEvent = CommonEvent | ExplorerEvent | TransferEvent | ConverterEvent | RenamerEvent | LoudnessEvent | RepairEvent | AnalyzerEvent | ScanEvent | StemsEvent | PlayerEvent | AutotagEvent | SystemEvent | PlaylistEvent | EditEvent;

export type AnalyzerEvent = { "action": "analyzerStart", files: number, } | { "action": "analyzerProgress", status: AnalyzerFileResult, } | { "action": "analyzerDone", stopped: boolean, disconnected: boolean, };

export type AnalyzerFileResult = { path: string, state: string, bpm: number | null, key: string | null, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, detectedGenre: string | null, similarityStatus: string | null, trackId: string | null, error: string | null, };

export type AudioFileFormat = "flac" | "aiff" | "mp3" | "mp4" | "wav" | "ogg";

export type AutotagEvent = { "action": "loadPlatforms", platforms: Array<AutotaggerPlatformInfo>, } | { "action": "configCallback", platform: string, response: ConfigCallbackResponse, } | { "action": "startTagging", files: number, type: string, } | { "action": "taggingProgress", status: TaggingStatusWrap, } | { "action": "taggingDone", path: string | null, data: TaggerFinishedData | null, } | { "action": "spotifyAuthorized", value: boolean, } | { "action": "repoManifest", manifest: JsonValue, } | { "action": "installPlatform", status: Status, error?: string, };

export type AutotaggerPlatformInfo = { builtIn: boolean, platform: PlatformInfo, 
/**
 * Encoded for UI
 */
icon: string, requiresAuth: boolean, supportedTags: Array<SupportedTag>, };

export type CommonEvent = { "action": "error", message: string, } | { "action": "notify", message: string, };

export type ConfigCallbackResponse = { "type": "updateConfig", config: JsonValue, } | { "type": "error", error: string, } | { "type": "empty" };

export type ConflictPolicy = "rename" | "skipIdentical" | "overwrite";

export type ConvertState = "done" | "skipped" | "failed";

export type ConvertStatus = { path: string, outputPath?: string, state: ConvertState, error?: string, };

export type ConverterEvent = { "action": "convertAudioDone", status: Status, outputPath?: string, error?: string, } | { "action": "converterStart", files: number, } | { "action": "converterProgress", status: ConvertStatus, } | { "action": "converterDone", stopped: boolean, };

export type DirectoryEntry = { children?: Array<DirectoryEntry>, path: string, };

export type DocParameter = { "type": "number", name: string, required: boolean, } | { "type": "string", name: string, required: boolean, };

export type DocSymbolType = "variable" | "property" | "function";

export type EditEvent = { "action": "editLoaded", path: string, meta: QuickTagFile | null, } | { "action": "editKeyAnalyzed", clipId: string, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, error: string | null, } | { "action": "editExportDone" } & EditOutcome | { "action": "editMixdownDone" } & EditOutcome | { "action": "editProjectsList", projects: Array<EditProjectSummary>, } | { "action": "editProjectLoaded", project: JsonValue, } | { "action": "editProjectSaved", id: string, updatedAt: number, } | { "action": "editAudioImported", originalPath: string, path: string, };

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

export type FrameName = { id3: string, vorbis: string, mp4: string, };

export type FullDocs = { variables: Array<SymbolDoc>, properties: Array<SymbolDoc>, functions: Array<SymbolDoc>, };

export type InitInfo = { version: string, os: string, arch: string, customPlatformCompat: number, startContext: JsonValue, renamerDocs: FullDocs, commit: string, workDir: string, dataDir: string, systemDirs: SystemDirs, };

export type JobStatus = "queued" | "scanning" | "running" | "deletingSource" | "paused" | "interrupted" | "completed" | "completedWithErrors" | "failed" | "cancelled";

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

export type LoudnessEvent = { "action": "loudnessStart", files: number, } | { "action": "loudnessProgress", status: LoudnessStatus, } | { "action": "loudnessDone", path: string, };

export type LoudnessStatus = { track: TrackLoudness, 
/**
 * 0.0 - 1.0
 */
progress: number, };

export type MatchReason = "fuzzy" | "isrc" | "id" | "album";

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

export type PlayerEvent = { "action": "playerLoad", title: string | null, artists: Array<string>, duration: number, } | { "action": "playerSync", playing: boolean, } | { "action": "waveformWave", wave: number, } | { "action": "waveformDone" };

export type PlaylistEvent = { "action": "playlistTree", nodes: Array<PlaylistNode>, } | { "action": "playlistNodeCreated", node: PlaylistNode, nodes: Array<PlaylistNode>, } | { "action": "playlistNodeUpdated", node: PlaylistNode, nodes: Array<PlaylistNode>, } | { "action": "playlistNodeDeleted", nodeId: string, nodes: Array<PlaylistNode>, } | { "action": "playlistTracks", nodeId: string, tracks: Array<PlaylistTrackItem>, } | { "action": "playlistTracksAdded", playlistId: string, added: number, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsRemoved", playlistId: string, removed: number, tracks: Array<PlaylistTrackItem>, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsDuplicated", playlistId: string, newItemIds: Array<string>, tracks: Array<PlaylistTrackItem>, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsReordered", playlistId: string, tracks: Array<PlaylistTrackItem>, } | { "action": "playlistM3uExported", count: number, } | { "action": "playlistM3uImported", node: PlaylistNode, count: number, nodes: Array<PlaylistNode>, };

export type PlaylistNode = { nodeId: string, parentId: string | null, kind: string, name: string, sortOrder: number, color: string, icon: string, smartRulesJson: string, smartLimit: number | null, smartSort: string, itemCount: number | null, createdAt: number, updatedAt: number, };

export type PlaylistTrackItem = { itemId: string, playlistId: string, position: number, trackId: string, path: string, filename: string, artist: string, title: string, album: string, genre: string, bpm: number | null, key: string | null, energy: number | null, rating: number | null, mood: string, comments: string, durationSec: number, available: boolean, analyzed: boolean, addedAt: number, };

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

export type ScanEvent = { "action": "analyzerScanning", filesFound: number, currentDir: string, } | { "action": "repairScanning", filesFound: number, currentDir: string, };

export type Status = "ok" | "error";

export type StemFileOutput = { name: string, path: string, };

export type StemModelInfo = { id: string, name: string, category: string, description: string, filename: string, bytes: number, stems: Array<string>, downloaded: boolean, };

export type StemsEvent = { "action": "stemsModels", models: Array<StemModelInfo>, } | { "action": "stemsCacheResult", path: string, modelId: string, ready: boolean, stems: Array<StemFileOutput>, } | { "action": "stemsStart", jobId: string, path: string, modelId: string, context: string | null, clipId: string | null, } | { "action": "stemsProgress", jobId: string, context: string | null, clipId: string | null, stage: string, progress: number, downloadedBytes: number, totalBytes: number, } | { "action": "stemsDone", jobId: string, path: string, modelId: string, context: string | null, clipId: string | null, stems: Array<StemFileOutput>, } | { "action": "stemsError", jobId: string, context: string | null, clipId: string | null, cancelled: boolean, error: string, };

export type SupportedTag = "title" | "artist" | "album" | "key" | "genre" | "style" | "releaseDate" | "publishDate" | "albumArt" | "otherTags" | "catalogNumber" | "trackId" | "releaseId" | "version" | "duration" | "albumArtist" | "remixer" | "trackNumber" | "trackTotal" | "discNumber" | "mood" | "syncedLyrics" | "unsyncedLyrics" | "label" | "explicit" | "metaTags" | "bpm" | "url" | "isrc";

export type SymbolDoc = { name: string, 
/**
 * In markdown format
 */
doc: string, kind: DocSymbolType, parameters: Array<DocParameter>, };

export type SyncBatch = { jobId: string, op: TransferOp, pairs: Array<[string, string]>, deleted: Array<string>, finished: boolean, };

export type SystemDirs = { music: string | null, downloads: string | null, documents: string | null, desktop: string | null, defaultStreamDir: string | null, defaultEditsDir: string | null, };

export type SystemEvent = { "action": "loadSettings", settings: JsonValue, } | { "action": "defaultCustomPlatformSettings", custom: JsonValue, } | { "action": "log", log: string, } | { "action": "init" } & InitInfo | { "action": "folderBrowser", entry: DirectoryEntry, base: boolean, path: string, } | { "action": "externalStorages", storages: Array<ExternalStorage>, } | { "action": "imageFileRead", path: string, data: string | null, error: string | null, } | { "action": "appUpdateStatus", status: string, message?: string, };

export type TaggerFinishedData = { failedFile: string, successFile: string, };

export type TaggingState = "ok" | "error" | "skipped";

export type TaggingStatus = { status: TaggingState, path: string, message: string | null, accuracy: number | null, usedShazam: boolean, releaseId: string | null, reason: MatchReason | null, };

export type TaggingStatusWrap = { status: TaggingStatus, platform: string, progress: number, };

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

export type TrackState = "analyzed" | "written" | "skipped" | "failed";

export type TransferEvent = { "action": "transferSnapshot", jobs: Array<TransferJobSummary>, } | { "action": "transferJobUpdated", job: TransferJobSummary, } | { "action": "transferBatchSynced", batch: SyncBatch, } | { "action": "transferJobRemoved", jobId: string, };

export type TransferItemError = { path: string, message: string, };

export type TransferJobOptions = { conflictPolicy: ConflictPolicy, verifyChecksum: boolean, sanitizeFatNames: boolean, };

export type TransferJobSummary = { jobId: string, op: TransferOp, status: JobStatus, sources: Array<string>, destDir: string, destLabel: string, paneId: string | null, options: TransferJobOptions, totalFiles: number, doneFiles: number, skippedFiles: number, failedFiles: number, totalBytes: number, doneBytes: number, speedBps: number, etaSec: number | null, currentFile: string | null, currentFileBytes: number, currentFileTotalBytes: number, errorMessage: string | null, warnings: Array<string>, recentErrors: Array<TransferItemError>, createdAt: number, updatedAt: number, startedAt: number | null, finishedAt: number | null, uiSynced: boolean, canResume: boolean, missingVolume: string | null, };

export type TransferOp = "copy" | "move" | "duplicate" | "delete" | "deletePermanent";
