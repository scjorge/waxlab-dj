// Generated from the Rust types by `waxlab-ui` (handlers::bindings, ts-rs). Do not edit:
// run `WL_UPDATE_BINDINGS=1 cargo test -p waxlab-ui bindings` after changing a message.

/** Every message the client can send */
export type ClientAction = ExplorerAction;

/** Every message the server can send */
export type ServerEvent = CommonEvent | ExplorerEvent;

export type CommonEvent = { "action": "error", message: string, };

export type ConflictPolicy = "rename" | "skipIdentical" | "overwrite";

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
