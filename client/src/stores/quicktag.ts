// The Tag view: its track list, the selected tracks, saving, saved tracks (6.1)
import { Notify } from 'quasar';
import { markRaw, ref, type Ref } from 'vue';
import { QTTrack, QuickTag, type QuickTagFile } from '../scripts/quicktag';
import { libraryState, loadLibraryDashboard, loadLibraryTracks, patchLibraryTracks, pathsOverlap, registerLibraryEvents, type LibraryQuickFilter, type LibraryTrackItem } from '../scripts/library';
import { playlistState } from '../scripts/playlists';
import { toUIPlaylist, type Playlist } from '../scripts/utils';
import router from '../scripts/router';
import { t } from '../scripts/i18n';
import type { EventOf } from '../scripts/protocol';
import { send, storeEvents } from './connection';
import { lock, onError } from './app';
import { settings, saveSettings } from './settings';
import { player } from './player';
import { playlists } from './files';

export type QuickTagTool = 'manual-tag' | 'auto-rename' | 'loudness' | 'convert' | 'analyzer' | 'repair';

export const quickTag: Ref<QuickTag> = ref(new QuickTag());

/** Callbacks between screens (one owner each: the Tag view) */
export const quickTagHooks: {
    onQuickTagEvent: (action: any, data?: any) => void;
    quickTagUnfocus: () => void;
    /** A tool to open on these files once the Tag view is up */
    pendingQuickTagTool: { tool: QuickTagTool; paths: string[] } | null;
} = {
    onQuickTagEvent: () => {},
    quickTagUnfocus: () => {},
    pendingQuickTagTool: null,
};

const emitQuickTag = (action: string, data?: any) => quickTagHooks.onQuickTagEvent(action, data);

// Track to open once the unsaved changes of the current one are dealt with
let nextQTTrack: QTTrack | undefined;
let pendingQuickTagPlaylistId: string | null = null;
let pendingSpecialLoadedPath: string | null = null;
// Rows filled from the library (no tags read yet): read on selection
const libraryStubPaths = new Set<string>();
let quickTagSaveHadError = false;

/** An error ended the pending saves */
export function quickTagSaveFailed() {
    if (quickTag.value.saving > 0) {
        quickTag.value.saving = 0;
        quickTagSaveHadError = true;
    }
}

const qtSettings = () => settings.value.quickTag;
const copyTrack = (track: QTTrack) => new QTTrack(JSON.parse(JSON.stringify(track)), qtSettings());

/** A row from the library: read its tags now */
function readStub(path: string) {
    if (!libraryStubPaths.has(path)) return;
    libraryStubPaths.delete(path);
    send('quickTagLoadTrack', { path, separators: qtSettings().separators });
}

/** Select a track (asks first when the current one has unsaved changes) */
export function loadQTTrack(track?: QTTrack, force = false) {
    if (force || !quickTag.value.track.isChanged()) {
        if (!track && !nextQTTrack)
            return;
        if (!track)
            track = quickTag.value.tracks.find(t => t.path == nextQTTrack!.path);

        const samePlayerTrack = !!track && player.value.path === track.path;

        // For autoplay
        if (!samePlayerTrack && player.value.playing)
            player.value.wasPlaying = true;

        quickTag.value.track.loadSingle(copyTrack(track!));
        if (track) readStub(track.path);
        if (!samePlayerTrack) {
            player.value.loadTrack(track!.path);
        }
        nextQTTrack = undefined;
        return;
    }
    // Prompt for unsaved changes
    nextQTTrack = track;
    emitQuickTag('onUnsavedChanges');
}

export function addQTTrack(track: QTTrack) {
    quickTag.value.track.addTrack(copyTrack(track));
    readStub(track.path);
}

/** Add or remove a track to the multitrack */
export function toggleQTTrack(track: QTTrack) {
    if (quickTag.value.track.getTrack(track.path)) {
        quickTag.value.track.removeTrack(track);
        return;
    }
    addQTTrack(track);
}

/** Save the selected tracks; false when any failed */
export async function saveQTTrack(): Promise<boolean> {
    quickTagSaveHadError = false;
    const changes = quickTag.value.track.getOutputs();
    for (const change of changes) {
        quickTag.value.saving += 1;
        send('quickTagSave', { changes: change });
    }
    await quickTag.value.waitForSave();
    return !quickTagSaveHadError;
}

/** Load the current folder (`settings.path`) or a playlist */
export function loadQuickTag(playlist?: Playlist, limit?: boolean) {
    const currentPath = settings.value.path;
    if (!playlist && currentPath && libraryState.scanning && libraryState.scanningRoots.some(r => pathsOverlap(r, currentPath))) {
        Notify.create({
            message: t('notify.libraryScanningFolder'),
            color: 'warning',
            textColor: 'black',
            position: 'top-right',
            timeout: 3200,
        });
        return;
    }
    const effectiveLimit = limit !== undefined
        ? limit
        : (currentPath ? !quickTag.value.expandedPaths.has(currentPath) : true);

    if (!playlist && currentPath && limit === false) {
        quickTag.value.expandedPaths.add(currentPath);
        const folderName = currentPath.split(/[\\/]/).filter(Boolean).pop() || currentPath;
        quickTag.value.loadJobs = quickTag.value.loadJobs.filter(
            j => !(j.scanning && j.path === currentPath)
        );
        quickTag.value.loadJobs.push({
            jobId: `pending:${currentPath}`,
            path: currentPath,
            folderName,
            paused: false,
            loaded: 0,
            total: 0,
            scanning: true,
        });
    }

    // Loading
    if (playlist || currentPath) {
        lock.value.locked = true;
        if (playlist || effectiveLimit) {
            quickTag.value.tracks = [];
        }
    }

    // Load playlist
    if (playlist) {
        send('quickTagLoad', { playlist: toUIPlaylist(playlist), separators: qtSettings().separators });
        quickTag.value.wasLimited = false;
        return;
    }

    // Load by path
    if (currentPath) {
        quickTag.value.loadedPath = currentPath;
        lock.value.locked = true;
        send('quickTagLoad', {
            path: currentPath,
            recursive: qtSettings().recursive,
            separators: qtSettings().separators,
            limit: effectiveLimit
        });
        saveSettings(false);
        // Save limit info
        quickTag.value.wasLimited = effectiveLimit;
    }
}

export function isTrackSaved(path?: string): boolean {
    if (!path) return false;
    return settings.value.savedTracks.includes(path);
}

/** Sync all edited track metadata in-memory across Library and Playlists immediately */
export function syncTrackMetadataInMemory(file: QuickTagFile) {
    if (!file?.path) return;
    const artistStr = Array.isArray(file.artists) ? file.artists.join(', ') : '';
    const genreStr = Array.isArray(file.genres) ? file.genres.join(', ') : '';
    const durSec = file.duration && file.duration > 0 ? file.duration / 1000 : undefined;
    const tags = (file.tags || {}) as Record<string, string[]>;
    const firstRaw = (keys: string[]): string => {
        for (const k of keys) {
            const v = tags[k];
            if (Array.isArray(v)) {
                const joined = v.map(s => String(s || '').trim()).filter(Boolean).join(', ');
                if (joined) return joined;
            }
        }
        return '';
    };
    const mood = firstRaw(['1T_MOOD', 'MOOD', 'TMOO', '©moo']);
    const comments = firstRaw(['COMM', 'COMMENT', '©cmt', 'COMMENTS']);
    const album = firstRaw(['TALB', 'ALBUM', '©alb']);
    const rating = typeof file.rating === 'number' && file.rating > 0 ? file.rating : null;

    patchLibraryTracks(tr => tr.path === file.path, tr => ({
        title: file.title || tr.title,
        artist: artistStr,
        album,
        genre: genreStr,
        year: file.year ?? null,
        bpm: file.bpm ?? null,
        key: file.key ?? null,
        mood,
        comments,
        rating,
        ...(durSec !== undefined ? { durationSec: durSec } : {}),
    }));
    for (const tr of playlistState.value.tracks) {
        if (tr.path === file.path) {
            tr.title = file.title || tr.title;
            tr.artist = artistStr;
            tr.album = album;
            tr.genre = genreStr;
            tr.bpm = file.bpm ?? null;
            tr.key = file.key ?? null;
            tr.mood = mood;
            tr.comments = comments;
            tr.rating = rating;
            if (durSec !== undefined) tr.durationSec = durSec;
        }
    }
    if (libraryState.dashboard) {
        if (router.currentRoute.value.path.startsWith('/library')) {
            loadLibraryDashboard();
        } else {
            libraryState.dashboard = null;
        }
    }
}

export function toggleSavedTrack(path?: string) {
    if (!path) return;
    const idx = settings.value.savedTracks.indexOf(path);
    if (idx >= 0) {
        settings.value.savedTracks.splice(idx, 1);
        if (quickTag.value.loadedPath === '__saved__') {
            quickTag.value.tracks = quickTag.value.tracks.filter(t => t.path !== path);
        }
    } else {
        settings.value.savedTracks.unshift(path);
    }
    saveSettings(false);
}

export function loadSavedTracks() {
    pendingSpecialLoadedPath = '__saved__';
    lock.value.locked = true;
    quickTag.value.wasLimited = false;
    send('quickTagLoadFiles', {
        paths: settings.value.savedTracks,
        separators: qtSettings().separators,
        path: '__saved__'
    });
}

export function loadLibraryTracksInQuickTag(filter: LibraryQuickFilter | null = null) {
    // Field filters ("no genre", …) are applied by the Tag view on top of the whole library
    quickTag.value.pendingFilter = filter;
    if (filter === 'duplicates') {
        // Copies share one track row, so the backend resolves every duplicate file path.
        // Mark the library as loaded now so opening Tag doesn't load the default folder meanwhile.
        quickTag.value.loadedPath = '__library__';
        quickTag.value.tracks = [];
        quickTag.value.failed = [];
        lock.value.locked = true;
        send('libraryDuplicatePaths');
        return;
    }
    withLibraryTracks(() => {
        const entries: [LibraryTrackItem, string][] = [];
        for (const item of libraryState.tracks) {
            if (!item.available) continue;
            entries.push([item, item.path]);
        }
        showLibraryStubs(entries);
    });
}

/** Runs `fn` once the library track list is in memory, loading it first if needed. */
function withLibraryTracks(fn: () => void) {
    if (libraryState.tracks.length > 0) {
        fn();
        return;
    }
    registerLibraryEvents();
    loadLibraryTracks();
    const timer = setInterval(() => {
        if (!libraryState.loading) {
            clearInterval(timer);
            fn();
        }
    }, 80);
}

/** Fills Tag with library metadata (no tag reads), one row per `[track, file path]`. */
function showLibraryStubs(entries: [LibraryTrackItem, string][]) {
    libraryStubPaths.clear();
    const mapped: QTTrack[] = [];
    for (const [item, path] of entries) {
        const ext = (path.split('.').pop() || 'mp3').toLowerCase();
        const format = (
            ['flac', 'aiff', 'mp3', 'mp4', 'wav', 'ogg'].includes(ext)
                ? ext
                : ext === 'aif'
                    ? 'aiff'
                    : ext === 'm4a'
                        ? 'mp4'
                        : 'mp3'
        ) as QuickTagFile['format'];
        const genres = item.genre
            ? item.genre.split(',').map(g => g.trim()).filter(Boolean)
            : [];
        const filename = path.split(/[\\/]/).pop() || item.filename;
        const qtf: QuickTagFile = {
            path,
            format,
            title: item.title || filename.replace(/\.[^.]+$/, ''),
            artists: item.artist ? [item.artist] : [],
            genres,
            bpm: item.bpm ?? null,
            rating: 0,
            tags: {},
            year: null,
            key: item.key ?? null,
            duration: item.durationSec > 0 ? Math.round(item.durationSec * 1000) : null,
            bitrate: null,
            sampleRate: null,
            bitDepth: null,
            channels: null,
            fileSize: null,
            modifiedAt: null,
        };
        libraryStubPaths.add(path);
        mapped.push(markRaw(new QTTrack(qtf, qtSettings())));
    }
    pendingSpecialLoadedPath = null;
    lock.value.locked = false;
    quickTag.value.loadedPath = '__library__';
    quickTag.value.tracks = mapped;
    quickTag.value.failed = [];
    quickTag.value.wasLimited = false;
    emitQuickTag('quickTagLoad');
}

export function loadPlaylistInQuickTag(nodeId: string) {
    pendingQuickTagPlaylistId = nodeId;
    playlists.selectNode(nodeId);
}

/** The tracks of a playlist arrived: open them in Tag when that was asked */
export function onPlaylistTracksForQuickTag(json: EventOf<'playlistTracks'>) {
    if (!pendingQuickTagPlaylistId || json.nodeId !== pendingQuickTagPlaylistId) return;
    pendingQuickTagPlaylistId = null;
    const allTracks = json.tracks || [];
    const paths = allTracks.filter((t: any) => t.available).map((t: any) => t.path);
    const missingCount = allTracks.length - paths.length;
    quickTag.value.wasLimited = false;
    quickTag.value.loadedPath = `__playlist__:${json.nodeId}`;
    if (missingCount > 0) {
        Notify.create({
            message: t('playlists.missingOnDisk', { count: missingCount }),
            color: 'warning',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
    }
    if (paths.length > 0) {
        pendingSpecialLoadedPath = `__playlist__:${json.nodeId}`;
        lock.value.locked = true;
        send('quickTagLoadFiles', {
            paths,
            separators: qtSettings().separators
        });
    } else {
        pendingSpecialLoadedPath = null;
        quickTag.value.tracks = [];
    }
}

export function registerQuickTagEvents() {
    storeEvents.on('quickTagLoad', (json) => {
        lock.value.locked = false;
        const pendingSpecial = pendingSpecialLoadedPath;
        if (pendingSpecial) {
            pendingSpecialLoadedPath = null;
            quickTag.value.loadedPath = pendingSpecial;
        } else {
            if (json.path && json.path !== '__saved__' && settings.value.path && json.path !== settings.value.path) {
                return;
            }
            quickTag.value.loadedPath = json.path || settings.value.path;
        }
        quickTag.value.loadJobs = quickTag.value.loadJobs.filter(
            j => !(j.scanning && j.path === (json.path || settings.value.path))
        );
        quickTag.value.tracks = json.data.files.map((t: QuickTagFile) => markRaw(new QTTrack(t, qtSettings())));
        quickTag.value.failed = json.data.failed;
        quickTag.value.wasLimited =
            quickTag.value.wasLimited &&
            (quickTag.value.tracks.length + quickTag.value.failed.length) >= 300;
        emitQuickTag('quickTagLoad');
    });
    storeEvents.on('quickTagLoadStart', (json) => {
        const jobPath = json.path || '';
        const folderName = jobPath === '__library__'
            ? t('nav.library')
            : jobPath === '__saved__'
                ? t('explorer.savedTracks')
                : (jobPath.split(/[\\/]/).filter(Boolean).pop() || jobPath || 'Playlist');
        quickTag.value.loadJobs = quickTag.value.loadJobs.filter(
            j => j.jobId !== json.jobId && !(j.scanning && j.path === jobPath)
        );
        quickTag.value.loadJobs.push({
            jobId: json.jobId,
            path: jobPath,
            folderName,
            paused: false,
            loaded: 0,
            total: json.total || 0,
            scanning: false,
        });
        if (jobPath === settings.value.path || jobPath === '__library__' || jobPath === '__saved__') {
            quickTag.value.loadedPath = jobPath;
            quickTag.value.tracks = [];
            quickTag.value.failed = [];
            quickTag.value.wasLimited = false;
        }
        lock.value.locked = false;
    });
    storeEvents.on('quickTagLoadScanning', (json) => {
        const job = quickTag.value.loadJobs.find(j => j.jobId === json.jobId);
        if (job) {
            job.scanning = true;
        }
    });
    storeEvents.on('quickTagLoadChunk', (json) => {
        lock.value.locked = false;
        const job = quickTag.value.loadJobs.find(j => j.jobId === json.jobId);
        if (job) {
            job.scanning = false;
            job.loaded = json.loaded ?? job.loaded;
            job.total = json.total ?? job.total;
        }
        // Only inject tracks into the visible list if this job belongs to the currently open folder or collection
        if (json.path !== settings.value.path && json.path !== quickTag.value.loadedPath) return;
        if (json.data?.files?.length) {
            const existing = new Set(quickTag.value.tracks.map(t => t.path));
            const mapped = json.data.files
                .filter((t: QuickTagFile) => !existing.has(t.path))
                .map((t: QuickTagFile) => markRaw(new QTTrack(t, qtSettings())));
            if (mapped.length > 0) {
                quickTag.value.tracks.push(...mapped);
            }
        }
        if (json.data?.failed?.length) {
            const existingFailed = new Set(quickTag.value.failed.map(f => f.path));
            const newFailed = json.data.failed.filter((f: any) => !existingFailed.has(f.path));
            if (newFailed.length > 0) {
                quickTag.value.failed.push(...newFailed);
            }
        }
        if ((json.loaded ?? 0) <= 300) {
            emitQuickTag('quickTagLoad');
        }
    });
    storeEvents.on('quickTagLoadDone', (json) => {
        lock.value.locked = false;
        quickTag.value.loadJobs = quickTag.value.loadJobs.filter(j => j.jobId !== json.jobId);
        if (json.disconnected) {
            Notify.create({
                message: t('err.driveDisconnected', { path: json.path }),
                color: 'warning',
                textColor: 'black',
                position: 'top-right',
                timeout: 4500,
            });
        }
        if (json.path === settings.value.path) {
            quickTag.value.wasLimited = !!json.cancelled;
            emitQuickTag('quickTagLoad');
        }
    });
    storeEvents.on('quickTagCoveredByParent', (json) => {
        lock.value.locked = false;
        quickTag.value.loadJobs = quickTag.value.loadJobs.filter(
            j => !(j.scanning && j.path === json.childPath)
        );
        const parentName = (json.parentPath || '').split(/[\\/]/).filter(Boolean).pop() || json.parentPath;
        Notify.create({
            message: t('qt.subfolderAlreadyScanning', { parent: parentName }),
            color: 'info',
            textColor: 'black',
            position: 'top-right',
            timeout: 3500,
        });
    });
    storeEvents.on('quickTagTrackLoaded', (json) => {
        const file: QuickTagFile | undefined = json.file;
        if (!file?.path) return;
        libraryStubPaths.delete(file.path);
        const full = markRaw(new QTTrack(file, qtSettings()));
        const idx = quickTag.value.tracks.findIndex(t => t.path === file.path);
        if (idx !== -1) {
            quickTag.value.tracks[idx] = full;
        }
        const selIdx = quickTag.value.track.tracks.findIndex(t => t.path === file.path);
        if (selIdx !== -1 && !quickTag.value.track.isChanged()) {
            const copy = copyTrack(full);
            if (quickTag.value.track.tracks.length === 1) {
                quickTag.value.track.loadSingle(copy);
            } else {
                quickTag.value.track.tracks[selIdx] = copy;
            }
        }
    });
    storeEvents.on('quickTagSaved', (json) => {
        libraryStubPaths.delete(json.path);
        const i = quickTag.value.tracks.findIndex((t) => t.path == json.path);
        if (i != -1) {
            quickTag.value.tracks[i] = markRaw(new QTTrack(json.file, qtSettings()));
        }
        if (json.file) {
            syncTrackMetadataInMemory(json.file);
        }
        quickTag.value.saving = Math.max(0, quickTag.value.saving - 1);
        emitQuickTag('quickTagSaved');
    });
    storeEvents.on('trackMetadataUpdated', (json) => {
        if (!json.file) return;
        const qtIdx = quickTag.value.tracks.findIndex(t => t.path === json.file.path);
        if (qtIdx !== -1) {
            quickTag.value.tracks[qtIdx] = markRaw(new QTTrack(json.file, qtSettings()));
        }
        syncTrackMetadataInMemory(json.file);
    });
    storeEvents.on('quickTagSaveError', (json) => {
        quickTag.value.saving = Math.max(0, quickTag.value.saving - 1);
        quickTagSaveHadError = true;
        if (!nextQTTrack && json.path) {
            const orig = quickTag.value.tracks.find((t) => t.path == json.path);
            if (orig) {
                quickTag.value.track.loadSingle(copyTrack(orig));
            }
        }
        onError(json.message);
    });
    storeEvents.on('libraryDuplicatePaths', (json) => {
        // A newer load replaced the duplicates request
        if (quickTag.value.pendingFilter !== 'duplicates') return;
        const items: { path: string; trackId: string }[] = json.items || [];
        withLibraryTracks(() => {
            const byId = new Map(libraryState.tracks.map(tr => [tr.trackId, tr]));
            const entries: [LibraryTrackItem, string][] = [];
            for (const it of items) {
                const tr = byId.get(it.trackId);
                if (tr) entries.push([tr, it.path]);
            }
            showLibraryStubs(entries);
        });
    });
}
