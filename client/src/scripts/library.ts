import { markRaw, reactive, shallowReactive } from 'vue';
import { t } from './i18n';
import { get1t } from './onetagger';
import { events } from './events';
import type { AudioFileFormat } from '../generated/protocol';
import { notify } from './notify';

export interface LibraryTrackItem {
    trackId: string;
    path: string;
    filename: string;
    artist: string;
    title: string;
    album?: string;
    genre: string;
    year?: number | null;
    bpm: number | null;
    key: string | null;
    energy: number | null;
    mood?: string;
    comments?: string;
    rating?: number | null;
    fileSize?: number;
    durationSec: number;
    analyzed: boolean;
    available: boolean;
    /** How the file is tagged, from the backend's format table; null when it cannot be tagged */
    format: AudioFileFormat | null;
}

export interface LibraryStatBucket {
    label: string;
    count: number;
    percent: number;
}

export interface LibraryDashboardStats {
    totalTracks: number;
    availableCount: number;
    missingCount: number;
    analyzedCount: number;
    totalSizeBytes: number;
    totalDurationSec: number;
    missingGenreCount: number;
    missingBpmCount: number;
    missingKeyCount: number;
    notAnalyzedCount: number;
    duplicateHashCount: number;
    losslessCount: number;
    mp3Count: number;
    aacCount: number;
    otherFormatCount: number;
    formats: LibraryStatBucket[];
    genres: LibraryStatBucket[];
    bpmBuckets: LibraryStatBucket[];
    topKeys: LibraryStatBucket[];
}

export const libraryState = reactive({
    tracks: [] as LibraryTrackItem[],
    totalCount: 0,
    analyzedCount: 0,
    loading: false,
    scanning: false,
    dashboard: null as LibraryDashboardStats | null,
    dashboardLoading: false,
    scanningRoots: [] as string[],
    scanProgress: {
        stage: 'scanning' as 'scanning' | 'indexing',
        folder: '',
        currentSubdir: '',
        folderIndex: 0,
        totalFolders: 0,
        dirsScanned: 0,
        loaded: 0,
        total: 0,
        added: 0,
    },
    error: null as string | null,
    searchQuery: '',
    onlyUnanalyzed: false,
});

function normPath(p: string): string {
    return p.trim().replace(/\\/g, '/').replace(/\/+$/, '');
}

/// Library can hold tens of thousands of tracks: keep the array reactive (add/replace/remove
/// trigger updates) but the track objects raw, so filters/sorts don't pay proxy + dependency
/// tracking per field. Always change a track through `patchLibraryTracks` (replaces the object).
export function setLibraryTracks(list: LibraryTrackItem[]) {
    libraryState.tracks = shallowReactive(list.map(t => markRaw(t)));
}

export function patchLibraryTracks(
    match: (tr: LibraryTrackItem) => boolean,
    patch: (tr: LibraryTrackItem) => Partial<LibraryTrackItem> | null,
): number {
    const arr = libraryState.tracks;
    let n = 0;
    for (let i = 0; i < arr.length; i++) {
        const tr = arr[i];
        if (!match(tr)) continue;
        const p = patch(tr);
        if (!p) continue;
        arr[i] = markRaw({ ...tr, ...p });
        n++;
    }
    return n;
}

export const recentlyAnalyzedPaths = reactive(new Set<string>());
export const analyzedPaths = reactive(new Set<string>());

export function markTrackAnalyzed(filePath: string) {
    const np = normPath(filePath);
    if (!np) return;
    recentlyAnalyzedPaths.add(filePath);
    recentlyAnalyzedPaths.add(np);
    analyzedPaths.add(filePath);
    analyzedPaths.add(np);
    const n = patchLibraryTracks(tr => !tr.analyzed && normPath(tr.path) === np, () => ({ analyzed: true }));
    libraryState.analyzedCount += n;
}

export function loadAnalyzedPaths() {
    const $1t = get1t();
    $1t.send('libraryGetAnalyzedPaths');
}

export function pathsOverlap(a: string, b: string): boolean {
    const na = normPath(a);
    const nb = normPath(b);
    if (!na || !nb) return false;
    return na === nb || na.startsWith(nb + '/') || nb.startsWith(na + '/');
}

export function isFolderInLibrary(folderPath: string): boolean {
    const $1t = get1t();
    const np = normPath(folderPath);
    const roots: string[] = Array.isArray($1t.settings.value.libraryRoots) ? $1t.settings.value.libraryRoots : [];
    const excluded: string[] = Array.isArray($1t.settings.value.libraryExcluded) ? $1t.settings.value.libraryExcluded : [];
    if (excluded.some(e => {
        const ne = normPath(e);
        return np === ne || np.startsWith(ne + '/');
    })) {
        return false;
    }
    return roots.some(r => {
        const nr = normPath(r);
        return np === nr || np.startsWith(nr + '/');
    });
}

export function isExactLibraryRoot(folderPath: string): boolean {
    const $1t = get1t();
    const np = normPath(folderPath);
    const roots: string[] = Array.isArray($1t.settings.value.libraryRoots) ? $1t.settings.value.libraryRoots : [];
    return roots.some(r => normPath(r) === np);
}

export function isExactLibraryExclusion(folderPath: string): boolean {
    const $1t = get1t();
    const np = normPath(folderPath);
    const excluded: string[] = Array.isArray($1t.settings.value.libraryExcluded) ? $1t.settings.value.libraryExcluded : [];
    return excluded.some(e => normPath(e) === np);
}

export function syncLibrarySettingsAndScan(scan = false) {
    const $1t = get1t();
    const roots = Array.isArray($1t.settings.value.libraryRoots) ? $1t.settings.value.libraryRoots : [];
    const excluded = Array.isArray($1t.settings.value.libraryExcluded) ? $1t.settings.value.libraryExcluded : [];
    $1t.settings.value.libraryRootsInitialized = true;
    $1t.saveSettings(false);
    if (scan) {
        const activeQtJobs = $1t.quickTag.value.loadJobs || [];
        const conflict = activeQtJobs.find((j: any) => roots.some((r: string) => pathsOverlap(r, j.path || '')));
        if (conflict) {
            notify(t('notify.tagScanningFolder', { name: conflict.folderName || conflict.path }), { tone: 'warning', timeout: 3200 });
            $1t.send('librarySyncConfig', { roots, excluded });
            return;
        }
        libraryState.scanning = true;
        libraryState.scanningRoots = [...roots];
        libraryState.scanProgress = {
            stage: 'scanning',
            folder: roots[0] || '',
            currentSubdir: roots[0] || '',
            folderIndex: 1,
            totalFolders: roots.length,
            dirsScanned: 0,
            loaded: 0,
            total: 0,
            added: 0,
        };
        $1t.send('libraryScanRoots', { roots, excluded });
    } else {
        $1t.send('librarySyncConfig', { roots, excluded });
    }
}

export function cancelLibraryScan() {
    libraryState.scanning = false;
    libraryState.scanningRoots = [];
    get1t().send('libraryScanCancel');
}

export function addLibraryRoot(folderPath: string) {
    const $1t = get1t();
    const clean = folderPath.trim();
    if (!clean) return;
    if (!Array.isArray($1t.settings.value.libraryRoots)) {
        $1t.settings.value.libraryRoots = [];
    }
    const np = normPath(clean);
    if (!$1t.settings.value.libraryRoots.some((r: string) => normPath(r) === np)) {
        $1t.settings.value.libraryRoots.push(clean);
    }
    // Remove from excluded if it was there
    if (Array.isArray($1t.settings.value.libraryExcluded)) {
        $1t.settings.value.libraryExcluded = $1t.settings.value.libraryExcluded.filter((e: string) => normPath(e) !== np);
    }
    syncLibrarySettingsAndScan(true);
}

export function removeLibraryRoot(folderPath: string) {
    const $1t = get1t();
    const np = normPath(folderPath);
    if (Array.isArray($1t.settings.value.libraryRoots)) {
        $1t.settings.value.libraryRoots = $1t.settings.value.libraryRoots.filter((r: string) => normPath(r) !== np);
    }
    syncLibrarySettingsAndScan(false);
    loadLibraryTracks();
}

/** Adds the folder as a library root, or removes it when it is one (the explorer's menu and the
 *  Tag list's library button); says which with a short notice */
export function toggleLibraryRoot(folderPath: string) {
    if (isExactLibraryRoot(folderPath)) {
        removeLibraryRoot(folderPath);
        notify(t('explorer.removeFromLibrary'), { tone: 'muted', timeout: 1600 });
    } else {
        addLibraryRoot(folderPath);
        notify(t('explorer.addToLibrary'), { tone: 'accent', timeout: 1800 });
    }
}

export function addLibraryExclusion(folderPath: string) {
    const $1t = get1t();
    const clean = folderPath.trim();
    if (!clean) return;
    if (!Array.isArray($1t.settings.value.libraryExcluded)) {
        $1t.settings.value.libraryExcluded = [];
    }
    const np = normPath(clean);
    if (!$1t.settings.value.libraryExcluded.some((e: string) => normPath(e) === np)) {
        $1t.settings.value.libraryExcluded.push(clean);
    }
    syncLibrarySettingsAndScan(false);
    loadLibraryTracks();
}

export function removeLibraryExclusion(folderPath: string) {
    const $1t = get1t();
    const np = normPath(folderPath);
    if (Array.isArray($1t.settings.value.libraryExcluded)) {
        $1t.settings.value.libraryExcluded = $1t.settings.value.libraryExcluded.filter((e: string) => normPath(e) !== np);
    }
    syncLibrarySettingsAndScan(true);
}

/** Dashboard "To do" filters that open the matching tracks in the Tag tab. */
export type LibraryQuickFilter = 'noGenre' | 'noBpm' | 'noKey' | 'notAnalyzed' | 'duplicates';

/** Same rules as the backend dashboard counts (duplicates are resolved by the backend). */
export function matchesLibraryQuickFilter(item: LibraryTrackItem, f: LibraryQuickFilter): boolean {
    switch (f) {
        case 'noGenre': return !(item.genre || '').trim();
        case 'noBpm': return !(item.bpm != null && item.bpm > 0);
        case 'noKey': return !(item.key || '').trim();
        case 'notAnalyzed': return !item.analyzed;
        default: return true;
    }
}

export function loadLibraryTracks() {
    const $1t = get1t();
    libraryState.loading = true;
    libraryState.error = null;
    $1t.send('libraryGetTracks', {
        query: '',
        onlyUnanalyzed: false,
        limit: 1000000,
    });
}

export function loadLibraryDashboard() {
    const $1t = get1t();
    libraryState.dashboardLoading = true;
    $1t.send('libraryDashboard');
}

let libRegistered = false;
export function registerLibraryEvents() {
    if (libRegistered) return;
    events.onPrefix('library', (json) => {
        if (json.action === 'libraryScanProgress') {
            libraryState.scanning = true;
            libraryState.scanProgress = {
                stage: json.stage || 'scanning',
                folder: json.folder || '',
                currentSubdir: json.currentSubdir || json.folder || '',
                folderIndex: json.folderIndex || 1,
                totalFolders: json.totalFolders || 1,
                dirsScanned: json.dirsScanned || 0,
                loaded: json.loaded || 0,
                total: json.total || 0,
                added: json.added || 0,
            };
        } else if (json.action === 'libraryAnalyzedPaths') {
            if (json.ok && Array.isArray(json.paths)) {
                analyzedPaths.clear();
                for (const p of json.paths) {
                    analyzedPaths.add(p);
                }
                for (const p of recentlyAnalyzedPaths) {
                    analyzedPaths.add(p);
                }
            }
        } else if (json.action === 'libraryTracksResults' || json.action === 'libraryScanDone') {
            libraryState.loading = false;
            libraryState.scanning = false;
            libraryState.scanningRoots = [];
            if (json.ok && json.data) {
                setLibraryTracks(json.data.tracks || []);
                libraryState.totalCount = json.data.totalCount || 0;
                libraryState.analyzedCount = json.data.analyzedCount || 0;
                for (const tr of libraryState.tracks) {
                    if (tr.analyzed) analyzedPaths.add(tr.path);
                }
            } else {
                libraryState.error = String(('error' in json && json.error) || 'Library error');
            }
            if (json.action === 'libraryScanDone' && libraryState.dashboard) {
                loadLibraryDashboard();
            }
        } else if (json.action === 'libraryDashboard') {
            libraryState.dashboardLoading = false;
            if (json.ok && json.data) {
                libraryState.dashboard = json.data;
            }
        }
    });
    libRegistered = true;
}
