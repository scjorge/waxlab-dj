// Generated from the Rust types by `waxlab-ui` (handlers::bindings, ts-rs). Do not edit:
// run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` after changing a message.

/** Every message the client can send */
export type ClientAction = ExplorerAction;

/** Every message the server can send */
export type ServerEvent = CommonEvent | ExplorerEvent | TransferEvent | ConverterEvent | RenamerEvent | LoudnessEvent | RepairEvent | AnalyzerEvent | ScanEvent;

export type AnalyzerEvent = { "action": "analyzerStart", files: number, } | { "action": "analyzerProgress", status: AnalyzerFileResult, } | { "action": "analyzerDone", stopped: boolean, disconnected: boolean, };

export type AnalyzerFileResult = { path: string, state: string, bpm: number | null, key: string | null, camelot: string | null, openKey: string | null, standardKey: string | null, confidence: number | null, detectedGenre: string | null, similarityStatus: string | null, trackId: string | null, error: string | null, };

export type CommonEvent = { "action": "error", message: string, };

export type ConflictPolicy = "rename" | "skipIdentical" | "overwrite";

export type ConvertState = "done" | "skipped" | "failed";

export type ConvertStatus = { path: string, outputPath?: string, state: ConvertState, error?: string, };

export type ConverterEvent = { "action": "convertAudioDone", status: Status, outputPath?: string, error?: string, } | { "action": "converterStart", files: number, } | { "action": "converterProgress", status: ConvertStatus, } | { "action": "converterDone", stopped: boolean, };

export type DocParameter = { "type": "number", name: string, required: boolean, } | { "type": "string", name: string, required: boolean, };

export type DocSymbolType = "variable" | "property" | "function";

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

export type JobStatus = "queued" | "scanning" | "running" | "deletingSource" | "paused" | "interrupted" | "completed" | "completedWithErrors" | "failed" | "cancelled";

export type LoudnessEvent = { "action": "loudnessStart", files: number, } | { "action": "loudnessProgress", status: LoudnessStatus, } | { "action": "loudnessDone", path: string, };

export type LoudnessStatus = { track: TrackLoudness, 
/**
 * 0.0 - 1.0
 */
progress: number, };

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

export type SymbolDoc = { name: string, 
/**
 * In markdown format
 */
doc: string, kind: DocSymbolType, parameters: Array<DocParameter>, };

export type SyncBatch = { jobId: string, op: TransferOp, pairs: Array<[string, string]>, deleted: Array<string>, finished: boolean, };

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
