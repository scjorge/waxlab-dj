// Generated from the Rust types by `waxlab-ui` (handlers::bindings, ts-rs). Do not edit:
// run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` after changing a message.

/** Every message the client can send */
export type ClientAction = ExplorerAction | AutotagAction | AnalyzerAction | LibraryAction | EditAction | ConverterAction | PlaylistsAction | PlayerAction | SystemAction | StreamAction | LoudnessAction | RenamerAction | StemsAction | TagsAction | TransferAction | ToolJobsAction | StandardizeAction | ExportAction;

/** Every message the server can send */
export type ServerEvent = CommonEvent | ExplorerEvent | ExplorerInfoEvent | TransferEvent | ConverterEvent | RenamerEvent | LoudnessEvent | RepairEvent | AnalyzerEvent | ScanEvent | StemsEvent | PlayerEvent | AutotagEvent | SystemEvent | PlaylistEvent | EditEvent | LibraryEvent | TrackWavesEvent | StreamEvent | TagsEvent | ToolJobsEvent | StandardizeEvent | ExportEvent;

export type AnalyzerAction = { "action": "analyzerStart", config: AnalyzerConfig, files?: Array<string> | null, } | { "action": "analyzerStop" } | { "action": "repairStart", config: RepairConfig, files?: Array<string> | null, } | { "action": "repairStop" };

export type AnalyzerConfig = { path?: string | null, subfolders?: boolean, analyzeBpm?: boolean, analyzeKey?: boolean, keyFormat?: string, overwriteBpm?: boolean, overwriteKey?: boolean, dryRun?: boolean, roundBpm?: boolean, analyzeSimilarity?: boolean, forceReanalyzeSimilarity?: boolean, useDiscogsEffnet?: boolean, saveGenreFromModel?: boolean, overwriteGenre?: boolean, };

export type AnalyzerEvent = { "action": "analyzerStart", files: number, } | { "action": "analyzerProgress", status: AnalyzerFileResult, } | { "action": "analyzerDone", stopped: boolean, disconnected: boolean, };

export type AnalyzerFileResult = { path: string, state: string, bpm: number | null, key: string | null, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, detectedGenre: string | null, similarityStatus: string | null, trackId: string | null, error: string | null, };

export type AppleMusicOptions = { 
/**
 * The folder playlist in Music that holds everything this destination syncs
 */
folderName: string, 
/**
 * With the whole library: also a "Library" playlist in that folder
 */
libraryPlaylist: boolean, 
/**
 * Make Music read the tags of files changed since the last sync
 */
refresh: boolean, };

export type ApplyMode = "none" | "track" | "album";

export type AudioFileFormat = "flac" | "aiff" | "mp3" | "mp4" | "wav" | "ogg";

export type AudioInfo = { durationMs: number | null, mime: string | null, };

export type AutotagAction = { "action": "loadPlatforms" } | { "action": "startTagging", config: TaggerConfigs, playlist?: UIPlaylist | null, } | { "action": "stopTagging" } | { "action": "configCallback", config: JsonValue, platform: string, id: string, } | { "action": "repoManifest" } | { "action": "installPlatform", id: string, version: string, isNative: boolean, } | { "action": "spotifyAuthorize", clientId: string, clientSecret: string, } | { "action": "spotifyAuthorized" };

export type AutotagEvent = { "action": "loadPlatforms", platforms: Array<AutotaggerPlatformInfo>, } | { "action": "configCallback", platform: string, response: ConfigCallbackResponse, } | { "action": "startTagging", files: number, 
/**
 * Always `autoTagger` (the Audio Features tagger was removed)
 */
type: "autoTagger", } | { "action": "taggingProgress", status: TaggingStatusWrap, } | { "action": "taggingDone", path: string | null, data: TaggerFinishedData | null, } | { "action": "spotifyAuthorized", value: boolean, } | { "action": "repoManifest", manifest: JsonValue, } | { "action": "installPlatform", status: Status, error?: string, };

export type AutotaggerPlatformInfo = { builtIn: boolean, platform: PlatformInfo, 
/**
 * Encoded for UI
 */
icon: string, requiresAuth: boolean, supportedTags: Array<SupportedTag>, };

export type BackupCompare = "sizeDate" | "content";

export type BackupConfirm = "firstSync" | "manyRemovals" | "otherFolder";

export type BackupCopyPreview = { path: string, state: BackupCopyState, 
/**
 * Why the sync of this copy waits for the user's word
 */
confirm: BackupConfirm | null, create: number, update: number, rename: number, remove: number, unchanged: number, collisions: number, 
/**
 * The first files of each list (relative to the copy)
 */
samples: Array<BackupSample>, 
/**
 * The copy could not be listed
 */
error: string | null, };

export type BackupCopyState = "ready" | "new" | "unplugged" | "otherFolder";

export type BackupCopyView = { path: string, state: BackupCopyState, 
/**
 * What the removed-files folder holds (drives without a trash)
 */
removedBytes: number, removedFiles: number, };

export type BackupOptions = { 
/**
 * The folder the copies follow (never written)
 */
reference: string, copies: Array<string>, compare: BackupCompare, 
/**
 * Read each copied file back and compare it with the original
 */
verify: boolean, 
/**
 * Delete removed files for good instead of the trash
 */
permanent: boolean, };

export type BackupRemovedTo = "trash" | "folder" | "deleted";

export type BackupSample = { action: PreviewAction, path: string, };

export type BeatGridNonTerminalMarker = { positionSec: number, beatsTillNext: number, };

export type BeatGridTerminalMarker = { positionSec: number, bpm: number, };

export type CollectionKind = "liked" | "playlist" | "album" | "artist";

export type CommonEvent = { "action": "error", message: string, code?: string, params?: { [key in string]: string }, } | { "action": "notify", message: string, };

export type ConfigCallbackResponse = { "type": "updateConfig", config: JsonValue, } | { "type": "error", error: string, } | { "type": "empty" };

export type ConflictPolicy = "rename" | "skipIdentical" | "overwrite";

export type ConvertState = "done" | "skipped" | "failed";

export type ConvertStatus = { path: string, outputPath?: string, state: ConvertState, error?: string, };

export type ConverterAction = { "action": "convertAudio", path: string, format: string, deleteOriginal: boolean, } | { "action": "converterStart", config: ConverterConfig, files?: Array<string> | null, } | { "action": "converterStop" };

export type ConverterConfig = { path?: string | null, outDir?: string | null, subfolders?: boolean, keepSubfolders?: boolean, 
/**
 * Preset id (`waxlab_media::presets`) or `"same"`
 */
format: string, sampleRate?: number | null, channels?: number | null, skipSameFormat?: boolean, overwrite?: boolean, copyTags?: boolean, 
/**
 * `keep`, `trash` or `delete`
 */
originalAction?: string, };

export type ConverterEvent = { "action": "convertAudioDone" } & FileOutcome | { "action": "converterStart", files: number, } | { "action": "converterProgress", status: ConvertStatus, } | { "action": "converterDone", stopped: boolean, };

export type CoverType = "CoverFront" | "CoverBack" | "Other" | "Artist" | "Icon" | "OtherIcon" | "Leaflet" | "Media" | "LeadArtist" | "Conductor" | "Band" | "Composer" | "Lyricist" | "RecordingLocation" | "DuringRecording" | "DuringPerformance" | "ScreenCapture" | "BrightFish" | "Illustration" | "BandLogo" | "PublisherLogo" | "Undefined";

export type DestinationKind = "m3u" | "appleMusic" | "backup";

export type DestinationState = "never" | "upToDate" | "pending" | "warnings" | "failed" | "stopped" | "running" | "unavailable";

export type DestinationView = { destination: ExportDestination, state: DestinationState, unavailable: Unavailable | null, 
/**
 * What changed since the last sync
 */
changes: Array<ExportChange>, 
/**
 * Chosen folders and playlists that were deleted
 */
missingChoices: Array<string>, last: ExportSyncSummary | null, 
/**
 * The sync running now
 */
runningJob: string | null, 
/**
 * A backup's copy folders
 */
copies: Array<BackupCopyView>, };

export type Device = { id: string, name: string, 
/**
 * Computer, Smartphone, Speaker, ...
 */
kind: string, active: boolean, };

export type DirectoryEntry = { children?: Array<DirectoryEntry>, path: string, };

export type DiscoveryClustersQuery = { numClusters?: number | null, genreFilter?: string, };

export type DiscoveryClustersResponse = { clusters: Array<VibeCluster>, totalIndexed: number, needsReanalysis: number, modelName: string, modelVersion: string, };

export type DiscoveryJourneyAlternativesQuery = { prevPath?: string | null, nextPath?: string | null, excludePaths?: Array<string>, maxBpmStep?: number, preferCompatibleKey?: boolean, matchMode?: string, minSimilarity?: number | null, limit?: number, };

export type DiscoveryJourneyAlternativesResponse = { alternatives: Array<JourneyAlternative>, };

export type DiscoveryJourneyQuery = { startPath: string, endPath?: string | null, steps?: number, maxBpmStep?: number, preferCompatibleKey?: boolean, energyArc: string, matchMode: string, minSimilarity?: number | null, lockedSlots?: Array<LockedJourneySlot>, };

export type DiscoveryJourneyResponse = { steps: Array<JourneyStep>, 
/**
 * Locked slots that couldn't be honoured and steps below the minimum similarity (shown to the user)
 */
warnings: Array<JourneyWarning>, needsReanalysis: number, 
/**
 * Analyzed tracks without an energy value (cleared by a formula upgrade until they are
 * analyzed again): the energy arc cannot steer by them
 */
tracksWithoutEnergy: number, modelName: string, modelVersion: string, };

export type DiscoveryMapQuery = { maxPoints?: number, genreFilter?: string, seedPaths?: Array<string>, 
/**
 * Pull the similarity reference away from these, like the seed search does
 */
negativePaths?: Array<string>, playlistNodeId?: string | null, minSimilarity?: number | null, };

export type DiscoveryMapResponse = { points: Array<GalaxyPoint>, totalIndexed: number, needsReanalysis: number, modelName: string, modelVersion: string, };

export type DiscoveryResponse = { seedCount: number, negativeCount: number, 
/**
 * Positive seeds without a sound analysis for the active model: they count with BPM, key and energy only
 */
seedsWithoutSound: number, avgBpm: number | null, topKeys: Array<string>, results: Array<DiscoveryTrackResult>, totalIndexed: number, 
/**
 * Tracks the active model can't see (analyzed only with the older model)
 */
needsReanalysis: number, modelName: string, modelVersion: string, };

export type DiscoverySeedQuery = { positivePaths?: Array<string>, negativePaths?: Array<string>, playlistNodeId?: string | null, excludeInAnyPlaylist?: boolean, weights?: DiscoveryWeights, bpmMin?: number | null, bpmMax?: number | null, allowHalfDoubleBpm?: boolean, allowedKeys?: Array<string>, genreFilter?: string, minSimilarity?: number | null, sortBy: string, limit?: number, };

export type DiscoveryTrackResult = { trackId: string, path: string, filename: string, artist: string, title: string, genre: string, bpm: number | null, key: string | null, energy: number | null, durationSec: number, sonicSimilarity: number, bpmScore: number, keyScore: number, energyScore: number, score: number, matchReasons: Array<string>, detectedStyles: Array<string>, inPlaylistsCount: number, available: boolean, };

export type DiscoveryWeights = { sonic?: number, bpm?: number, key?: number, energy?: number, };

export type DocParameter = { "type": "number", name: string, required: boolean, } | { "type": "string", name: string, required: boolean, };

export type DocSymbolType = "variable" | "property" | "function";

export type DownloadRequest = { track: StreamTrack, outputDir: string, template: string, tidalQuality?: string | null, convertFormat?: string | null, };

export type DuplicatePath = { path: string, trackId: string, format: AudioFileFormat | null, };

export type DurationUpdate = { path: string, durationSec: number, };

export type EditAction = { "action": "editPickFile" } | { "action": "editLoad", path: string, } | { "action": "editAnalyzeKey", path: string, clipId: string, } | { "action": "editExport" } & ExportRequest | { "action": "editMixdown" } & MixdownRequest | { "action": "editJoinClips" } & JoinRequest | { "action": "editStopRender" } | { "action": "editListProjects" } | { "action": "editCreateProject", name: string, copyAudio: boolean, } | { "action": "editLoadProject", id: string, } | { "action": "editSaveProject", project: JsonValue, } | { "action": "editRenameProject", id: string, name: string, } | { "action": "editDeleteProject", id: string, } | { "action": "editFolderCreate", name: string, } | { "action": "editFolderRename", id: string, name: string, } | { "action": "editFolderDelete", id: string, } | { "action": "editProjectMoveToFolder", projectId: string, folderId?: string | null, } | { "action": "editFoldersImportLegacy" } & LegacyFolders | { "action": "editImportAudio", projectId: string, path: string, copyAudio: boolean, };

export type EditEvent = { "action": "editFilePicked", path: string | null, } | { "action": "editLoaded", path: string, meta: QuickTagFile | null, } | { "action": "editKeyAnalyzed", clipId: string, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, error: string | null, } | { "action": "editRenderProgress", progress: number, } | { "action": "editExportDone" } & RenderOutcome | { "action": "editMixdownDone" } & RenderOutcome | { "action": "editJoinDone", joinId: string, outcome: RenderOutcome, } | { "action": "editProjectsList", projects: Array<EditProjectSummary>, folders: Array<EditProjectFolder>, } | { "action": "editProjectLoaded", project: { id: string, [key: string]: JsonValue }, } | { "action": "editProjectSaved", id: string, updatedAt: number, } | { "action": "editAudioImported", originalPath: string, path: string, };

export type EditProjectFolder = { id: string, name: string, };

export type EditProjectSummary = { id: string, name: string, copyAudio: boolean, createdAt: number, updatedAt: number, trackCount: number, clipCount: number, 
/**
 * The folder it is in (none: "No folder")
 */
folderId: string | null, };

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
overwrite?: boolean | null, conflictPolicy?: ConflictPolicy | null, verifyChecksum?: boolean | null, sanitizeFatNames?: boolean | null, } | { "action": "explorerReveal", path: string, } | { "action": "explorerInfo", id: number, paths: Array<string>, } | { "action": "explorerInfoCancel", id: number, };

export type ExplorerEntry = { path: string, filename: string, dir: boolean, playlist: boolean, isAudio: boolean, ext: string, size: number, mtimeSec: number, readonly: boolean, };

export type ExplorerEvent = { "action": "explorerList", paneId: string | null, path: string, entries: Array<ExplorerEntry>, } | { "action": "explorerList", paneId: string | null, path: string | null, error: string, } | { "action": "explorerOpDone", op: ExplorerOp, paneId: string | null, pairs?: Array<[string, string]>, createdPath?: string, };

export type ExplorerInfoAudio = { durationMs: number | null, sampleRate: number | null, channels: number | null, 
/**
 * Integer bits per sample; None for floating point or unknown
 */
bitDepth: number | null, float: boolean, 
/**
 * Average bitrate: size over duration
 */
bitrateKbps: number | null, title: string | null, artist: string | null, bpm: string | null, key: string | null, };

export type ExplorerInfoEvent = { "action": "explorerInfo", id: number, items: Array<ExplorerInfoItem>, totals: ExplorerInfoTotals, 
/**
 * Only for a single audio file
 */
audio: ExplorerInfoAudio | null, done: boolean, 
/**
 * Stopped before the end: the totals are partial
 */
stopped: boolean, } | { "action": "explorerInfoFailed", id: number, message: string, code: string | null, params: { [key in string]: string }, };

export type ExplorerInfoFormat = { format: string, files: number, bytes: number, };

export type ExplorerInfoItem = { path: string, name: string, dir: boolean, 
/**
 * Lowercase extension, empty for a folder
 */
ext: string, 
/**
 * The audio format (`FORMATS` id), when it is an audio file
 */
format: string | null, modifiedSec: number | null, readonly: boolean, };

export type ExplorerInfoTotals = { bytes: number, files: number, dirs: number, audioFiles: number, 
/**
 * Folders or items that could not be read (no permission, gone)
 */
unreadable: number, 
/**
 * Space per audio format, largest first
 */
formats: Array<ExplorerInfoFormat>, };

export type ExplorerOp = "rename" | "mkdir";

export type ExportAction = { "action": "exportList" } | { "action": "exportSave", destination: ExportDestination, } | { "action": "exportDelete", id: string, } | { "action": "exportHistory", id: string, } | { "action": "exportPreview", id: string, } | { "action": "exportSync", id: string, retryFailed: boolean, 
/**
 * Apple Music: also check that every track added before is still in Music
 */
fullCheck: boolean, 
/**
 * Backup: go ahead with the copies that wait for the user's confirmation
 */
confirm: boolean, } | { "action": "exportStop" } | { "action": "exportBackupEmptyRemoved", id: string, };

export type ExportChange = { key: string, label: string, kind: ExportChangeKind, 
/**
 * Tracks at the last sync (none for an added item)
 */
tracksBefore: number | null, 
/**
 * Tracks now (none for a removed item)
 */
tracksNow: number | null, };

export type ExportChangeKind = "added" | "changed" | "removed";

export type ExportConflict = "skip" | "replace" | "keepBoth";

export type ExportDestination = { 
/**
 * Empty for a new one (the backend gives it an id)
 */
id: string, name: string, kind: DestinationKind, selection: ExportSelection, m3u?: M3uOptions | null, music?: AppleMusicOptions | null, backup?: BackupOptions | null, };

export type ExportDropReason = "notSelected" | "renamed" | "destinationMoved";

export type ExportEvent = { "action": "exportDestinations", destinations: Array<DestinationView>, kinds: Array<DestinationKind>, } | { "action": "exportHistory", destId: string, history: Array<ExportSyncSummary>, } | { "action": "exportPreview", destId: string, rows: Array<PreviewRow>, } | { "action": "exportBackupPreview", destId: string, copies: Array<BackupCopyPreview>, 
/**
 * Why nothing would happen at all (the reference is gone or empty)
 */
refused: ExportProblemCause | null, } | { "action": "exportRefused", destId: string | null, reason: ExportRefusal, } | { "action": "exportSaved", destId: string, } | { "action": "exportDone", destId: string, name: string, summary: ExportSyncSummary, };

export type ExportLayout = "subfolders" | "flat";

export type ExportMusicErrorKind = "notInstalled" | "permission" | "timeout" | "notFound" | "failed";

export type ExportNote = { "note": "alreadyInMusic" } | { "note": "addedToMusic" } | { "note": "tagsRefreshed" } | { "note": "formatNotInMusic", format: string, } | { "note": "notAddedByMusic" } | { "note": "playlist", change: ExportNoteChange, tracks: number, 
/**
 * Music lists another number of tracks than were put in
 */
musicLists: number | null, 
/**
 * Tracks of the playlist that are not in Music (not added, or missing files)
 */
notInMusic: number, } | { "note": "removedFromMusic" } | { "note": "m3u", change: ExportNoteChange, missing: number, } | { "note": "editedOutside" } | { "note": "nameTaken" } | { "note": "trashed", why: ExportDropReason, } | { "note": "leftEdited", why: ExportDropReason, } | { "note": "backupCopied", change: ExportNoteChange, } | { "note": "backupRenamed" } | { "note": "backupRemoved", to: BackupRemovedTo, } | { "note": "backupConfirm", reason: BackupConfirm, } | { "note": "backupUnavailable" } | { "note": "backupRemovalsHeld", count: number, } | { "note": "music", kind: ExportMusicErrorKind, detail: string, 
/**
 * The tags of a track already in Music were not refreshed
 */
refresh: boolean, } | { "note": "failed", error: string, code: string | null, params: { [key in string]: string }, };

export type ExportNoteChange = "unchanged" | "created" | "updated";

export type ExportOptions = { 
/**
 * `wav`, `aiff`, `flac`, `mp3`, `m4a`, `ogg` or `opus` (an encoding preset id also works)
 */
format: string, 
/**
 * `"16"`, `"24"` or `"f32"` (WAV, AIFF, FLAC; AIFF and FLAC have no float)
 */
bitDepth?: string | null, 
/**
 * CBR bitrate: MP3, AAC, Opus
 */
bitrateKbps?: number | null, 
/**
 * MP3 VBR level 0–9 (wins over the bitrate)
 */
vbrQuality?: number | null, 
/**
 * FLAC compression 0–8
 */
compression?: number | null, 
/**
 * Vorbis quality 0–10
 */
vorbisQuality?: number | null, 
/**
 * None: the source's rate (the highest among the clips)
 */
sampleRate?: number | null, mono: boolean, 
/**
 * Triangular dither when the result is 16-bit
 */
dither: boolean, normalize: Normalize, tags: ExportTags, };

export type ExportPlaylistChoice = { "kind": "none" } | { "kind": "all" } | { "kind": "chosen", nodes: Array<string>, };

export type ExportProblem = { cause: ExportProblemCause, count: number, 
/**
 * One of the items, to show
 */
example: string | null, };

export type ExportProblemCause = "missingFile" | "writeFailed" | "notOurs" | "editedByUser" | "keptAbsolute" | "musicPermission" | "musicNotInstalled" | "musicTimeout" | "musicFailed" | "countMismatch" | "folderGone" | "choiceGone" | "referenceGone" | "referenceEmpty" | "copyUnavailable" | "needsConfirmation" | "checksumMismatch" | "removalsHeld" | "nameCollision" | "deferred" | "linkSkipped";

export type ExportRefusal = "busy" | "notFound" | "unavailable" | "noName" | "noFolder" | "sameFolder" | "notSupported" | "nothingToRetry" | "nothingChosen" | "storeUnavailable" | "kindChanged" | "noReference" | "noCopies" | "unsafeFolder";

export type ExportRequest = { path: string, startSec: number, endSec: number, fadeInSec: number, fadeOutSec: number, gainDb: number, 
/**
 * Format `"same"` keeps the source format
 */
options: ExportOptions, 
/**
 * Replace the source when the format is the same; otherwise `<stem> (edit).<ext>`
 */
overwrite: boolean, };

export type ExportSelection = { 
/**
 * Every track of the library, as one list ("Library")
 */
library: boolean, playlists: ExportPlaylistChoice, };

export type ExportSyncResult = "completed" | "warnings" | "failed" | "stopped";

export type ExportSyncSummary = { jobId: string, startedAt: number, finishedAt: number, result: ExportSyncResult, 
/**
 * A retry of the failed items of the sync before
 */
retry: boolean, created: number, updated: number, removed: number, unchanged: number, tracksAdded: number, tracksLinked: number, missing: number, failed: number, problems: Array<ExportProblem>, 
/**
 * The items a retry takes again (`playlist:<id>`, `library`, `track:<path>`)
 */
failedKeys: Array<string>, };

export type ExportTags = { title?: string | null, artist?: string | null, album?: string | null, genre?: string | null, bpm?: string | null, key?: string | null, };

export type ExternalStorage = { name: string, path: string, fsType: string, readOnly: boolean, totalBytes: number, freeBytes: number, };

export type False = false;

export type FileOutcome = { "status": "ok", outputPath: string, } | { "status": "error", error: string, 
/**
 * Translatable form of `error` (`errors.<code>`), when the app knows the error
 */
code?: string, params?: { [key in string]: string }, };

export type FolderEntry = { path: string, filename: string, dir: boolean, playlist: boolean, };

export type FrameName = { id3: string, vorbis: string, mp4: string, };

export type FullDocs = { variables: Array<SymbolDoc>, properties: Array<SymbolDoc>, functions: Array<SymbolDoc>, };

export type GainMode = "track" | "album" | "both";

export type GalaxyPoint = { trackId: string, path: string, title: string, artist: string, genre: string, bpm: number | null, key: string | null, energy: number | null, similarity: number | null, x: number, y: number, };

export type HotCuePoint = { index: number, positionMs: number, color: string, name: string, };

export type ID3Binary = { comments: Array<ID3Comment>, unsync_lyrics: Array<ID3Comment>, popularimeter: ID3Popularimeter | null, };

export type ID3Comment = { lang: string, description: string, text: string, };

export type ID3Popularimeter = { email: string, rating: number, counter: number, };

export type InitInfo = { version: string, 
/**
 * Fingerprint of the message contract the server speaks; the client compares it with the
 * `PROTOCOL_VERSION` it was built with
 */
protocolVersion: string, os: string, arch: string, customPlatformCompat: number, 
/**
 * The interface's `StartContext` (how the app was started)
 */
startContext: StartContext, renamerDocs: FullDocs, commit: string, workDir: string, dataDir: string, systemDirs: SystemDirs, };

export type ItemQuery = { state?: ItemState | null, search?: string | null, afterSeq: number | null, limit: number, };

export type ItemState = "done" | "skipped" | "failed" | "missing";

export type JobStatus = "queued" | "scanning" | "running" | "deletingSource" | "paused" | "interrupted" | "completed" | "completedWithErrors" | "failed" | "cancelled";

export type JoinRequest = { 
/**
 * Chosen by the interface, sent back in `editJoinDone`
 */
joinId: string, 
/**
 * The open project, whose `audio/` folder gets the file; none: an unsaved project
 */
projectId?: string | null, 
/**
 * The first clip's name: the file is `<name> (joined).wav`
 */
name: string, 
/**
 * The clips as they sit on the timeline, with the sound they must have in the file
 */
clips: Array<MixdownClip>, };

export type JourneyAlternative = { track: DiscoveryTrackResult, prevBpmDelta: number | null, prevKeyRelation: string, prevSonic: number, nextBpmDelta: number | null, nextKeyRelation: string, nextSonic: number, transitionScore: number, };

export type JourneyStep = { stepIndex: number, track: DiscoveryTrackResult, bpmDelta: number | null, keyRelation: string, transitionScore: number, };

export type JourneyWarning = { 
/**
 * Position in the journey (0 = start track)
 */
index: number, path: string, 
/**
 * Locked slots: "duplicate" | "noEmbedding" | "notFound" | "outOfRange".
 * Chosen tracks: "belowMinSimilarity" (no track reached the minimum similarity)
 */
reason: string, };

export type JsonValue = number | string | boolean | Array<JsonValue> | { [key in string]: JsonValue } | null;

export type LegacyFolders = { folders: Array<EditProjectFolder>, 
/**
 * Project id → folder id
 */
projects: { [key in string]: string }, };

export type LibraryAction = { "action": "similarityFind", query: SimilarityQuery, } | { "action": "similarityScoreTracks", sourcePath: string, targetTrackIds: Array<string>, } | { "action": "similarityStats" } | { "action": "similarityRebuildIndex" } | { "action": "similarityPurgeMissing" } | { "action": "similarityRootsList", streamDownloadDir?: string | null, } | { "action": "similarityRootRelink", rootId: string, newPath: string, } | { "action": "similarityRelocateMissing", oldPath: string, newPath: string, } | { "action": "discoveryBySeeds", query: DiscoverySeedQuery, } | { "action": "discoveryJourney", query: DiscoveryJourneyQuery, } | { "action": "discoveryJourneyAlternatives", query: DiscoveryJourneyAlternativesQuery, } | { "action": "discoveryGalaxyMap", query: DiscoveryMapQuery, } | { "action": "discoveryClusters", query: DiscoveryClustersQuery, } | { "action": "discoveryTrackSearch", query: string, limit?: number | null, } | { "action": "librarySyncConfig", roots: Array<string>, excluded: Array<string>, } | { "action": "libraryGetTracks", query?: string | null, onlyUnanalyzed?: boolean | null, limit?: number | null, } | { "action": "libraryGetAnalyzedPaths" } | { "action": "libraryDashboard" } | { "action": "libraryDuplicatePaths" } | { "action": "libraryTrackWaves", trackIds: Array<string>, } | { "action": "libraryScanRoots", roots: Array<string>, excluded: Array<string>, } | { "action": "libraryScanCancel" };

export type LibraryDashboardStats = { totalTracks: number, availableCount: number, missingCount: number, analyzedCount: number, totalSizeBytes: number, totalDurationSec: number, 
/**
 * The pending-work counts (no genre, BPM or key, not analyzed) cover only the files that
 * are there: their pills open the Tag view, which lists only those
 */
missingGenreCount: number, missingBpmCount: number, missingKeyCount: number, notAnalyzedCount: number, duplicateHashCount: number, losslessCount: number, mp3Count: number, aacCount: number, otherFormatCount: number, formats: Array<LibraryStatBucket>, genres: Array<LibraryStatBucket>, bpmBuckets: Array<LibraryStatBucket>, topKeys: Array<LibraryStatBucket>, };

export type LibraryEvent = { "action": "similarityResults", ok: boolean, data?: SimilarityResponse, error?: string, } | { "action": "similarityTrackScores", ok: boolean, data?: TrackScoresResponse, error?: string, } | { "action": "discoveryResults", ok: boolean, data?: DiscoveryResponse, error?: string, } | { "action": "discoveryJourneyResults", ok: boolean, data?: DiscoveryJourneyResponse, error?: string, } | { "action": "discoveryMapResults", ok: boolean, data?: DiscoveryMapResponse, error?: string, } | { "action": "discoveryJourneyAlternativesResults", ok: boolean, data?: DiscoveryJourneyAlternativesResponse, error?: string, } | { "action": "discoveryClustersResults", ok: boolean, data?: DiscoveryClustersResponse, error?: string, } | { "action": "discoveryTrackSearchResults", ok: boolean, data?: Array<TrackSummary>, error?: string, } | { "action": "similarityStats", ok: boolean, stats?: SimilarityStats, error?: string, } | { "action": "libraryAnalyzedPaths", ok: boolean, paths?: Array<string>, error?: string, } | { "action": "libraryDashboard", ok: boolean, data?: LibraryDashboardStats, error?: string, } | { "action": "libraryTracksResults", ok: boolean, data?: LibraryTracksResponse, error?: string, } | { "action": "similarityPurged", ok: boolean, purged?: number, stats?: SimilarityStats, error?: string, } | { "action": "similarityRoots", autoUpdated: number, roots: Array<LibraryRootInfo>, missingSamples: Array<string>, } | { "action": "similarityRootRelinked", updated: number, roots: Array<LibraryRootInfo>, missingSamples: Array<string>, } | { "action": "similarityMissingRelocated", updated: number, roots: Array<LibraryRootInfo>, missingSamples: Array<string>, } | { "action": "libraryConfigSynced", ok: boolean, } | { "action": "libraryDuplicatePaths", items: Array<DuplicatePath>, } | { "action": "libraryDurationsUpdated", updates: Array<DurationUpdate>, } | { "action": "libraryScanProgress" } & ScanProgress | { "action": "libraryScanDone" } & ScanDone;

export type LibraryRootInfo = { rootId: string, volumeUuid: string, label: string, lastMountPath: string, kind: string, trackCount: number, missingCount: number, mounted: boolean, };

export type LibraryStatBucket = { label: string, count: number, percent: number, };

export type LibraryTrackItem = { trackId: string, path: string, filename: string, artist: string, title: string, album: string, genre: string, year: number | null, bpm: number | null, key: string | null, energy: number | null, mood: string, comments: string, rating: number | null, fileSize: number, durationSec: number, analyzed: boolean, available: boolean, 
/**
 * How the file is tagged (FORMATS); None for a format that cannot be tagged
 */
format: AudioFileFormat | null, };

export type LibraryTracksResponse = { tracks: Array<LibraryTrackItem>, totalCount: number, analyzedCount: number, };

export type LockedJourneySlot = { index: number, path: string, };

export type LoudnessAction = { "action": "loudnessStart", config: LoudnessConfig, files?: Array<string> | null, } | { "action": "loudnessStop" };

export type LoudnessConfig = { path?: string, subfolders?: boolean, 
/**
 * Target loudness in LUFS (-18 = ReplayGain 2.0, -23 = EBU R128)
 */
target?: number, mode?: GainMode, 
/**
 * Lower the gain so the (true) peak doesn't go over 0 dBFS
 */
preventClipping?: boolean, 
/**
 * Skip files / folders which already have ReplayGain tags
 */
skipTagged?: boolean, 
/**
 * Only analyze, don't write tags
 */
dryRun?: boolean, 
/**
 * 0 = number of CPUs
 */
threads?: number, 
/**
 * Change the volume of the audio itself (destructive)
 */
apply?: ApplyMode, 
/**
 * Copy originals into `BACKUP_FOLDER` before changing their volume
 */
backup?: boolean, };

export type LoudnessEvent = { "action": "loudnessStart", files: number, } | { "action": "loudnessProgress", status: LoudnessStatus, } | { "action": "loudnessDone", path: string, };

export type LoudnessStatus = { track: TrackLoudness, 
/**
 * 0.0 - 1.0
 */
progress: number, };

export type M3uFormat = "m3u8" | "m3u";

export type M3uOptions = { folder: string, format: M3uFormat, paths: M3uPaths, layout: ExportLayout, conflict: ExportConflict, };

export type M3uPaths = "absolute" | "relative";

export type MatchOutcome = { matches: Array<StreamTrackMatch>, } | { error: string, };

export type MatchReason = "fuzzy" | "isrc" | "id" | "album";

export type MixdownClip = { path: string, 
/**
 * The track the clip is on: track files of a mixdown group by it
 */
trackId?: string, 
/**
 * Name of that track (the name of its file)
 */
trackName?: string, timelineStart: number, trimStart: number, trimEnd: number, fadeIn: number, fadeOut: number, gainDb: number, pan: number, normalize?: boolean, loudnessLufs?: number, comp?: boolean, hpfHz?: number, lpfHz?: number, eqLowDb?: number, eqMidDb?: number, eqHighDb?: number, delayMix?: number, delayMs?: number, reverbMix?: number, tempoRatio?: number, preservePitch?: boolean, pitchSemitones?: number, };

export type MixdownRequest = { clips: Array<MixdownClip>, options: ExportOptions, outputDir?: string | null, outputName?: string | null, 
/**
 * Only this part of the timeline (the loop region); none: the whole arrangement
 */
range?: TimeRange | null, targets: RenderTargets, };

export type MultipleMatchesSort = "Default" | "Oldest" | "Newest";

export type NewNode = { parentId?: string | null, 
/**
 * `folder`, `playlist` or `smart`
 */
kind: string, name: string, color?: string, smartRulesJson?: string, smartLimit?: number | null, smartSort?: string, };

export type NodeUpdate = { nodeId: string, name?: string | null, 
/**
 * `null` moves the node to the top level
 */
parentId?: string | null | null, color?: string | null, smartRulesJson?: string | null, smartLimit?: number | null | null, smartSort?: string | null, };

export type Normalize = { "mode": "off" } | { "mode": "loudness", lufs: number, ceiling: number, } | { "mode": "peak", db: number, };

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

export type PlatformTaggerConfig = Record<string, Record<string, JsonValue>>;

export type PlaybackInfo = { trackId: string, audioQuality: string, mimeType: string | null, codecs: string | null, encryptionType: string | null, urls: Array<string>, };

export type PlayerAction = { "action": "waveform", path: string, } | { "action": "_waveformRead" } | { "action": "playerLoad", path: string, } | { "action": "playerPlay" } | { "action": "playerPause" } | { "action": "playerSeek", pos: number, } | { "action": "playerVolume", volume: number, } | { "action": "playerStop" };

export type PlayerCommand = { "command": "state" } | { "command": "devices" } | { "command": "play", uri: string, device: string | null, } | { "command": "transfer", device: string, play: boolean, } | { "command": "resume" } | { "command": "pause" } | { "command": "next" } | { "command": "previous" } | { "command": "seek", position: number, } | { "command": "volume", volume: number, };

export type PlayerEvent = { "action": "playerLoad", title: string | null, artists: Array<string>, duration: number, } | { "action": "playerSync", playing: boolean, } | { "action": "waveformWave", wave: number, } | { "action": "waveformDone" };

export type PlayerState = { playing: boolean, 
/**
 * ms
 */
position: number, track: StreamTrack | null, device: string | null, deviceId: string | null, volume: number | null, devices: Array<Device> | null, };

export type PlaylistEvent = { "action": "playlistTree", nodes: Array<PlaylistNode>, } | { "action": "playlistNodeCreated", node: PlaylistNode, nodes: Array<PlaylistNode>, } | { "action": "playlistNodeUpdated", node: PlaylistNode, nodes: Array<PlaylistNode>, } | { "action": "playlistNodeDeleted", nodeId: string, nodes: Array<PlaylistNode>, } | { "action": "playlistTracks", nodeId: string, tracks: Array<PlaylistTrackItem>, } | { "action": "playlistTracksAdded", playlistId: string, added: number, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsRemoved", playlistId: string, removed: number, tracks: Array<PlaylistTrackItem>, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsDuplicated", playlistId: string, newItemIds: Array<string>, tracks: Array<PlaylistTrackItem>, nodes: Array<PlaylistNode>, } | { "action": "playlistItemsReordered", playlistId: string, tracks: Array<PlaylistTrackItem>, } | { "action": "playlistM3uExported", count: number, } | { "action": "playlistM3uImported", node: PlaylistNode, count: number, nodes: Array<PlaylistNode>, };

export type PlaylistFormat = "m3u";

export type PlaylistNode = { nodeId: string, parentId: string | null, kind: "folder" | "playlist" | "smart", name: string, sortOrder: number, color: string, icon: string, smartRulesJson: string, smartLimit: number | null, smartSort: string, itemCount: number | null, createdAt: number, updatedAt: number, };

export type PlaylistTrackItem = { itemId: string, playlistId: string, position: number, trackId: string, path: string, filename: string, artist: string, title: string, album: string, genre: string, bpm: number | null, key: string | null, energy: number | null, rating: number | null, mood: string, comments: string, durationSec: number, available: boolean, analyzed: boolean, addedAt: number, };

export type PlaylistsAction = { "action": "generatePlaylist", paths: Array<string>, } | { "action": "playlistListTree" } | { "action": "playlistCreateNode" } & NewNode | { "action": "playlistUpdateNode" } & NodeUpdate | { "action": "playlistReorderNodes", parentId?: string | null, orderedNodeIds: Array<string>, } | { "action": "playlistDeleteNode", nodeId: string, } | { "action": "playlistGetTracks", nodeId: string, } | { "action": "playlistAddTracks", playlistId: string, paths: Array<string>, } | { "action": "playlistRemoveItems", playlistId: string, itemIds: Array<string>, } | { "action": "playlistDuplicateItems", playlistId: string, itemIds: Array<string>, } | { "action": "playlistReorderItems", playlistId: string, orderedItemIds: Array<string>, } | { "action": "playlistExportM3u", nodeId: string, destPath: string, } | { "action": "playlistImportM3u", m3uPath: string, parentId?: string | null, name?: string | null, };

export type PreviewAction = "create" | "update" | "remove" | "keep";

export type PreviewRow = { action: PreviewAction, label: string, tracks: number, };

export type QuickTagData = { files: Array<QuickTagFile>, failed: Array<QuickTagFailed>, };

export type QuickTagFailed = { path: string, error: string, };

export type QuickTagFile = { path: string, format: AudioFileFormat, title: string, artists: Array<string>, genres: Array<string>, bpm: number | null, rating: number, tags: { [key in string]: Array<string> }, year: number | null, key: string | null, duration: number | null, bitrate: number | null, sampleRate: number | null, bitDepth: number | null, channels: number | null, fileSize: number | null, modifiedAt: number | null, };

export type RenameOutcome = { from: string, to: string, state: RenameState, error: string | null, };

export type RenameState = "done" | "skipped" | "failed";

export type RenamerAction = { "action": "renamerSyntaxHighlight", template: string, } | { "action": "renamerAutocomplete", template: string, } | { "action": "renamerPreview", config: RenamerConfig, files?: Array<string> | null, } | { "action": "renamerStart", config: RenamerConfig, files?: Array<string> | null, } | { "action": "renamerStop" };

export type RenamerConfig = { path?: string, outDir?: string | null, template?: string, copy: boolean, subfolders: boolean, overwrite: boolean, separator: string, keepSubfolders: boolean, };

export type RenamerEvent = { "action": "renamerSyntaxHighlight", html: string, } | { "action": "renamerAutocomplete", suggestions: Array<SymbolDoc>, offset: number, } | { "action": "renamerPreview", files: Array<[string, string]>, } | { "action": "renamerLoading", loaded: number, } | { "action": "renamerStart", files: number, } | { "action": "renamerProgress", done: number, total: number, outcome: RenameOutcome, } | { "action": "renamerDone", stopped?: boolean, error?: string, results: Array<RenameOutcome>, };

export type RenderOutcome = { "status": "ok", outputPath: string, files: Array<string>, sampleRate: number | null, } | { "status": "cancelled", files: Array<string>, } | { "status": "error", error: string, code?: string, params?: { [key in string]: string }, files: Array<string>, };

export type RenderTargets = "master" | "tracks" | "both";

export type RepairConfig = { path?: string | null, subfolders?: boolean, 
/**
 * Only report, change nothing
 */
dryRun?: boolean, };

export type RepairEvent = { "action": "repairStart", files: number, dryRun: boolean, } | { "action": "repairProgressBatch", okDelta: number, items: Array<RepairFileResult>, } | { "action": "repairDone", stopped: boolean, fixedCount: number, };

export type RepairFileResult = { path: string, state: "ok" | "needs_fix" | "fixed" | "failed", issues: Array<string>, actions: Array<string>, error: string | null, };

export type ResumeRefusal = "busy" | "notResumable" | "badRequest";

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

export type SeparateRequest = { path: string, modelId: string, jobId: string, 
/**
 * Echoed back so the UI knows which view asked
 */
context?: string | null, clipId?: string | null, 
/**
 * Separate again even when cached
 */
force?: boolean | null, };

export type SeratoAutotags = { bpm: number | null, autoGainDb: number | null, gainDb: number | null, };

export type SeratoBeatGrid = { nonTerminal: Array<BeatGridNonTerminalMarker>, terminal: BeatGridTerminalMarker, };

export type SimilarTrackResult = { trackId: string, path: string, filename: string, artist: string, title: string, genre: string, bpm: number | null, key: string | null, energy: number | null, durationSec: number, sonicSimilarity: number, djCompatibility: number, score: number, matchReasons: Array<string>, available: boolean, };

export type SimilarityQuery = { path: string, mode: string, limit?: number, bpmTolerance?: number | null, onlyCompatibleKey?: boolean, sameGenreOnly?: boolean, minSimilarity?: number | null, };

export type SimilarityResponse = { source: TrackSummary, results: Array<SimilarTrackResult>, totalIndexed: number, modelName: string, modelVersion: string, };

export type SimilarityStats = { totalTracks: number, totalFiles: number, analyzedEmbeddings: number, missingFiles: number, modelName: string, modelVersion: string, embeddingDim: number, dbPath: string, };

export type SpotifyConfig = { clientId: string, clientSecret: string, };

export type StandardizeAction = { "action": "standardizeStart", request: StandardizeRequest, } | { "action": "standardizeStop" };

export type StandardizeEvent = { "action": "standardizeRefused", reason: StandardizeRefusal, } | { "action": "standardizeDone", jobId: string, stopped: boolean, simulate: boolean, through: number, left: number, };

export type StandardizeRefusal = "busy" | "noSteps" | "noPlatforms" | "noLibrary" | "outsideLibrary" | "folderGone" | "unavailable";

export type StandardizeRequest = { 
/**
 * The standardize profile's name (shown in the panel)
 */
profile: string, scope: StandardizeScope, steps: StandardizeSteps, 
/**
 * Write nothing: the steps with a dry run run it, the others only list their files
 */
simulate: boolean, };

export type StandardizeScope = { "kind": "library" } | { "kind": "folder", path: string, };

export type StandardizeSteps = { 
/**
 * Repair has no profiles: on means probe and fix
 */
repair: boolean, autotag?: TaggerConfigs | null, analyzer?: AnalyzerConfig | null, renamer?: RenamerConfig | null, converter?: ConverterConfig | null, loudness?: LoudnessConfig | null, };

export type StartContext = { serverMode: boolean, startPath: string | null, expose: boolean, browser: boolean, };

export type Status = "ok" | "error";

export type StemFileOutput = { name: string, path: string, };

export type StemModelInfo = { id: string, name: string, category: string, description: string, filename: string, bytes: number, stems: Array<string>, downloaded: boolean, };

export type StemsAction = { "action": "stemsListModels" } | { "action": "stemsCheckCache", path: string, modelId: string, } | { "action": "stemsSeparate" } & SeparateRequest | { "action": "stemsCancel", jobId: string, };

export type StemsEvent = { "action": "stemsModels", models: Array<StemModelInfo>, } | { "action": "stemsCacheResult", path: string, modelId: string, ready: boolean, stems: Array<StemFileOutput>, } | { "action": "stemsStart", jobId: string, path: string, modelId: string, context: string | null, clipId: string | null, } | { "action": "stemsProgress", jobId: string, context: string | null, clipId: string | null, stage: string, progress: number, downloadedBytes: number, totalBytes: number, } | { "action": "stemsDone", jobId: string, path: string, modelId: string, context: string | null, clipId: string | null, stems: Array<StemFileOutput>, } | { "action": "stemsError", jobId: string, context: string | null, clipId: string | null, cancelled: boolean, error: string, };

export type StreamAction = { "action": "ytdlpVersion" } | { "action": "ytdlpUpdate" } | { "action": "streamStatus" } | { "action": "streamConfigure", platform: Platform, clientId: string, clientSecret?: string | null, apiKey?: string | null, } | { "action": "streamLogin", platform: Platform, } | { "action": "streamLoginCancel", platform: Platform, } | { "action": "streamLogout", platform: Platform, } | { "action": "streamLibrary", platform: Platform, } | { "action": "streamTracks", platform: Platform, kind: CollectionKind, id: string, cursor?: string | null, } | { "action": "streamArtist", platform: Platform, id: string, } | { "action": "streamSearch", platform: Platform, query: string, cursor?: string | null, } | { "action": "streamMatch", track: StreamTrack, targets: Array<Platform>, } | { "action": "streamPlayer", player: PlayerCommand, } | { "action": "streamTidalPlay", trackId: string, audioQuality?: string | null, } | { "action": "streamAudioPlay", platform: Platform, trackId: string, url: string, } | { "action": "streamDownload" } & DownloadRequest | { "action": "streamDownloadedKeys" };

export type StreamCollection = { platform: Platform, kind: CollectionKind, id: string, name: string, subtitle: string | null, art: string | null, count: number | null, url: string | null, 
/**
 * Tracks can't be read (eg. Spotify playlists of other users)
 */
locked: boolean, };

export type StreamEvent = { "action": "streamError", platform: Platform, context: string, message: string, needsLogin: boolean, trackId?: string, } | { "action": "streamStatus", platforms: Array<PlatformStatus>, } | { "action": "streamLoginUrl", platform: Platform, url: string, userCode: string | null, } | { "action": "streamLibrary", platform: Platform, collections: Array<StreamCollection>, } | { "action": "streamTracks", platform: Platform, kind: CollectionKind, id: string, append: boolean, page: TrackPage, } | { "action": "streamArtist", platform: Platform, id: string, albums: Array<StreamCollection>, } | { "action": "streamLink", platform: Platform, target: Platform, } & ({ track: StreamTrack, } | { collection: StreamCollection, }) | { "action": "streamSearch", platform: Platform, query: string, append: boolean, results: SearchResults, } | { "action": "streamMatch", platform: Platform, id: string, isrc: string | null, results: { [key in string]: MatchOutcome }, } | { "action": "streamPlayer", platform: Platform, state: PlayerState, } | { "action": "streamTidalPlay", platform: Platform, trackId: string, playback: PlaybackInfo, } | { "action": "streamAudioPlay", platform: Platform, trackId: string, url: string, } | { "action": "streamDownload", platform: Platform, trackId: string, path: string, dir: string, 
/**
 * The conversion asked for failed: `path` is the file as downloaded
 */
convertError?: string, } | { "action": "streamDownloadedKeys", keys: Array<string>, } | { "action": "ytdlpVersion", version: string | null, } | { "action": "ytdlpUpdateResult", ok: boolean, version?: string, error?: string, };

export type StreamMatchReason = "isrc" | "name";

export type StreamTrack = { platform: Platform, id: string, title: string, artists: Array<string>, album?: string | null, 
/**
 * To open the album the track is on
 */
albumId?: string | null, 
/**
 * ms
 */
duration?: number | null, isrc?: string | null, url: string, art?: string | null, explicit: boolean, };

export type StreamTrackMatch = { track: StreamTrack, reason: StreamMatchReason, 
/**
 * 0.0 - 1.0
 */
score: number, };

export type StylesOptions = "default" | "onlyGenres" | "onlyStyles" | "mergeToGenres" | "mergeToStyles" | "stylesToGenre" | "genresToStyle" | "customTag";

export type SupportedTag = "title" | "artist" | "album" | "key" | "genre" | "style" | "releaseDate" | "publishDate" | "albumArt" | "otherTags" | "catalogNumber" | "trackId" | "releaseId" | "version" | "duration" | "albumArtist" | "remixer" | "trackNumber" | "trackTotal" | "discNumber" | "mood" | "syncedLyrics" | "unsyncedLyrics" | "label" | "explicit" | "metaTags" | "bpm" | "url" | "isrc";

export type SymbolDoc = { name: string, 
/**
 * In markdown format
 */
doc: string, kind: DocSymbolType, parameters: Array<DocParameter>, };

export type SyncBatch = { jobId: string, op: TransferOp, pairs: Array<[string, string]>, deleted: Array<string>, finished: boolean, };

export type SystemAction = { "action": "init" } | { "action": "exit" } | { "action": "saveSettings", settings: JsonValue, } | { "action": "loadSettings" } | { "action": "defaultCustomPlatformSettings" } | { "action": "browse", path?: string | null, context?: string | null, } | { "action": "browser", url: string, } | { "action": "openSettingsFolder" } | { "action": "openPrivacySettings" } | { "action": "openFolder", path: string, } | { "action": "openFile", path: string, } | { "action": "revealFile", path: string, } | { "action": "readImageFile", path: string, } | { "action": "getLog" } | { "action": "appSelfUpdate", url: string, } | { "action": "folderBrowser", path: string, child: string, base: boolean, } | { "action": "externalStorages" };

export type SystemDirs = { music: string | null, downloads: string | null, documents: string | null, desktop: string | null, defaultStreamDir: string | null, defaultEditsDir: string | null, };

export type SystemEvent = { "action": "browse", path: string, context: string | null, } | { "action": "loadSettings", settings: JsonValue, } | { "action": "defaultCustomPlatformSettings", custom: PlatformTaggerConfig, } | { "action": "log", log: string, } | { "action": "init" } & InitInfo | { "action": "folderBrowser", entry: DirectoryEntry, base: boolean, path: string, } | { "action": "externalStorages", storages: Array<ExternalStorage>, } | { "action": "imageFileRead", path: string, data: string | null, error: string | null, } | { "action": "appUpdateStatus", status: string, message?: string, };

export type TagChange = { "type": "raw", tag: string, value: Array<string>, } | { "type": "rating", value: number, } | { "type": "genre", value: Array<string>, } | { "type": "remove", tag: string, } | { "type": "removePicture", kind: CoverType, } | { "type": "addPictureBase64", kind: CoverType, description: string, data: string, mime: string, } | { "type": "id3Comments", comments: Array<ID3Comment>, } | { "type": "id3UnsynchronizedLyrics", lyrics: Array<ID3Comment>, } | { "type": "id3Popularimeter", popm: ID3Popularimeter, };

export type TagChanges = { changes: Array<TagChange>, path: string, separators: TagSeparators, id3v24: boolean, id3CommLang?: string | null, };

export type TagEditorFile = { tags: { [key in string]: string }, filename: string, format: AudioFileFormat, path: string, images: Array<TagEditorImage>, id3: ID3Binary | null, };

export type TagEditorImage = { mime: string, data: string, kind: CoverType, description: string, width: number, height: number, };

export type TagSeparators = { id3: string, vorbis?: string | null, mp4: string, };

export type TaggerConfig = { platforms: Array<string>, path?: string | null, tags: Array<SupportedTag>, 
/**
 * Advanced
 */
separators: TagSeparators, id3v24: boolean, 
/**
 * Overwrite all tags
 */
overwrite: boolean, 
/**
 * Which tags to overwrite
 */
overwriteTags: Array<SupportedTag>, threads: number, 
/**
 * From 0 to 1
 */
strictness: number, mergeGenres: boolean, albumArtFile: boolean, camelot: boolean, parseFilename: boolean, filenameTemplate?: string | null, shortTitle: boolean, matchDuration: boolean, 
/**
 * In seconds
 */
maxDurationDifference: number, matchById: boolean, multipleMatches: MultipleMatchesSort, postCommand?: string | null, stylesOptions: StylesOptions, stylesCustomTag?: FrameName | null, trackNumberLeadingZeroes: number, enableShazam: boolean, forceShazam: boolean, skipTagged: boolean, includeSubfolders: boolean, onlyYear: boolean, titleRegex?: string | null, moveSuccess: boolean, moveSuccessPath?: string | null, moveFailed: boolean, moveFailedPath?: string | null, writeLrc: boolean, enhancedLrc: boolean, capitalizeGenres: boolean, id3CommLang?: string | null, removeAllCovers: boolean, 
/**
 * Tag the same track on multiple platforms
 */
multiplatform: boolean, 
/**
 * Fetch all results instead of the most likely ones (used for (future) manual tag)
 */
fetchAllResults: boolean, albumTagging: boolean, 
/**
 * % of tracks that have to be from one album to be considered as the correct
 */
albumTaggingRatio: number, 
/**
 * Renamer template
 */
coverFilename?: string | null, 
/**
 * Platform specific. Format: `{ platform: { custom_option: value }}`
 */
custom: PlatformTaggerConfig, spotify?: SpotifyConfig | null, };

export type TaggerConfigs = { "type": "autoTagger" } & TaggerConfig;

export type TaggerFinishedData = { failedFile: string, successFile: string, };

export type TaggingState = "ok" | "error" | "skipped";

export type TaggingStatus = { status: TaggingState, path: string, message: string | null, accuracy: number | null, usedShazam: boolean, releaseId: string | null, reason: MatchReason | null, };

export type TaggingStatusWrap = { status: TaggingStatus, platform: string, progress: number, };

export type TagsAction = { "action": "quickTagLoad", path?: string | null, playlist?: UIPlaylist | null, recursive?: boolean | null, separators: TagSeparators, limit?: boolean | null, } | { "action": "quickTagLoadFiles", paths: Array<string>, separators: TagSeparators, path?: string | null, } | { "action": "quickTagLoadTrack", path: string, separators: TagSeparators, } | { "action": "quickTagLoadPause", jobId: string, paused: boolean, } | { "action": "quickTagLoadCancel", jobId: string, } | { "action": "quickTagSave", changes: TagChanges, } | { "action": "quickTagFolder", path?: string | null, subdir?: string | null, } | { "action": "tagEditorFolder", path?: string | null, subdir?: string | null, recursive?: boolean | null, } | { "action": "tagEditorLoad", path: string, } | { "action": "tagEditorSave", changes: TagChanges, } | { "action": "trackCuesLoad", path: string, } | { "action": "trackCuesSave", path: string, mainCueMs?: number | null, hotCues: Array<HotCuePoint>, savedLoops?: Array<SavedLoopPoint> | null, trackColor?: string | null, bpmLock?: boolean | null, beatgrid?: SeratoBeatGrid | null, autotags?: SeratoAutotags | null, };

export type TagsEvent = { "action": "quickTagCoveredByParent", parentPath: string, childPath: string, } | { "action": "quickTagLoad", path: string, data: QuickTagData, jobId?: string, loaded?: number, total?: number, } | { "action": "quickTagLoadStart", jobId: string, path: string, total: number, } | { "action": "quickTagLoadChunk", jobId: string, path: string, data: QuickTagData, loaded: number, total: number, } | { "action": "quickTagLoadScanning", jobId: string, path: string, } | { "action": "quickTagLoadDone", jobId: string, path: string, total: number, cancelled: boolean, disconnected?: boolean, } | { "action": "quickTagTrackLoaded", file: QuickTagFile, } | { "action": "quickTagSaved", path: string, file: QuickTagFile, } | { "action": "quickTagSaveError", path: string, message: string, } | { "action": "quickTagFolder", files: Array<FolderEntry>, path: string, } | { "action": "tagEditorFolder", files: Array<FolderEntry>, path: string, recursive: boolean, } | { "action": "tagEditorLoad", data: TagEditorFile, } | { "action": "trackMetadataUpdated", path: string, file: QuickTagFile, } | { "action": "tagEditorSave" } | { "action": "trackCuesLoaded", path: string, ok: boolean, data?: TrackCueData, error?: string, } | { "action": "trackCuesSaved", path: string, ok: boolean, error?: string, };

export type TimeRange = { startSec: number, endSec: number, };

export type ToolJobItem = { seq: number, state: ItemState, path: string, 
/**
 * The error, or what changed (new name, detected values, gain…)
 */
message: string | null, 
/**
 * The file written, when it is not `path`
 */
output: string | null, };

export type ToolJobStatus = "running" | "completed" | "completedWithErrors" | "stopped" | "interrupted";

export type ToolJobSummary = { jobId: string, kind: ToolKind, status: ToolJobStatus, total: number, done: number, skipped: number, failed: number, missing: number, 
/**
 * Unix seconds
 */
createdAt: number, finishedAt: number | null, 
/**
 * The parent job, when this one is a phase of it
 */
parentId: string | null, 
/**
 * Its place among the parent's phases (1 = the first tool; 0 = the parent's listing)
 */
phase: number | null, 
/**
 * A parent's tools, in order (empty for other jobs)
 */
plan: Array<ToolKind>, };

export type ToolJobsAction = { "action": "toolJobsList" } | { "action": "toolJobItems", jobId: string, query: ItemQuery, } | { "action": "toolJobStop", jobId: string, } | { "action": "toolJobDelete", jobId: string, } | { "action": "toolJobsClearFinished" } | { "action": "toolJobResume", jobId: string, };

export type ToolJobsEvent = { "action": "toolJobsList", jobs: Array<ToolJobSummary>, } | { "action": "toolJobUpdated", job: ToolJobSummary, current: string | null, } | { "action": "toolJobRemoved", jobId: string, } | { "action": "toolJobItems", jobId: string, afterSeq: number | null, items: Array<ToolJobItem>, end: boolean, } | { "action": "toolJobResumeRefused", jobId: string, reason: ResumeRefusal, };

export type ToolKind = "converter" | "loudness" | "renamer" | "repair" | "analyzer" | "autotag" | "standardize" | "export" | "exportTracks" | "exportPlaylists" | "exportBackup";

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

export type TrackPage = { tracks: Array<StreamTrack>, next: string | null, total: number | null, };

export type TrackScoreEntry = { sonic: number, dj: number, };

export type TrackScoresResponse = { sourcePath: string, sourceTrackId: string | null, sourceAnalyzed: boolean, modelName: string, modelVersion: string, scores: { [key in string]: TrackScoreEntry }, };

export type TrackState = "analyzed" | "written" | "skipped" | "failed";

export type TrackSummary = { trackId: string, path: string, filename: string, artist: string, title: string, genre: string, bpm: number | null, key: string | null, energy: number | null, durationSec: number, };

export type TrackWave = { trackId: string, peaks: Array<number>, };

export type TrackWavesEvent = { "action": "libraryTrackWaves", waves: Array<TrackWave>, };

export type TransferAction = { "action": "transferList" } | { "action": "transferPause", jobId: string, } | { "action": "transferResume", jobId: string, } | { "action": "transferCancel", jobId: string, cleanupPartial?: boolean | null, } | { "action": "transferRetryFailed", jobId: string, } | { "action": "transferPrioritize", jobId: string, } | { "action": "transferDismiss", jobId: string, } | { "action": "transferClearFinished" } | { "action": "transferMarkUiSynced", jobId: string, };

export type TransferEvent = { "action": "transferSnapshot", jobs: Array<TransferJobSummary>, } | { "action": "transferJobUpdated", job: TransferJobSummary, } | { "action": "transferBatchSynced", batch: SyncBatch, } | { "action": "transferJobRemoved", jobId: string, };

export type TransferItemError = { path: string, message: string, };

export type TransferJobOptions = { conflictPolicy: ConflictPolicy, verifyChecksum: boolean, sanitizeFatNames: boolean, };

export type TransferJobSummary = { jobId: string, op: TransferOp, status: JobStatus, sources: Array<string>, destDir: string, destLabel: string, paneId: string | null, options: TransferJobOptions, totalFiles: number, doneFiles: number, skippedFiles: number, failedFiles: number, totalBytes: number, doneBytes: number, speedBps: number, etaSec: number | null, currentFile: string | null, currentFileBytes: number, currentFileTotalBytes: number, errorMessage: string | null, warnings: Array<string>, recentErrors: Array<TransferItemError>, createdAt: number, updatedAt: number, startedAt: number | null, finishedAt: number | null, uiSynced: boolean, canResume: boolean, missingVolume: string | null, };

export type TransferOp = "copy" | "move" | "duplicate" | "delete" | "deletePermanent";

export type True = true;

export type UIPlaylist = { data: string, filename: string, format: PlaylistFormat, };

export type Unavailable = "folderGone" | "notSupported" | "musicNotInstalled" | "referenceGone";

export type VibeCluster = { clusterId: number, label: string, trackCount: number, avgBpm: number | null, avgEnergy: number | null, topGenres: Array<string>, topKeys: Array<string>, tracks: Array<DiscoveryTrackResult>, };

/** Fingerprint of this contract; `init` carries the server's (`protocolVersion`) */
export const PROTOCOL_VERSION = "f62ce6510051b6d8";
