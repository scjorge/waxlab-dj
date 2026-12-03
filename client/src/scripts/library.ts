import { reactive } from 'vue';
import { Notify } from 'quasar';
import { get1t } from './onetagger';

export interface LibraryTrackItem {
    trackId: string;
    path: string;
    filename: string;
    artist: string;
    title: string;
    genre: string;
    bpm: number | null;
    key: string | null;
    energy: number | null;
    durationSec: number;
    analyzed: boolean;
    available: boolean;
}

export const libraryState = reactive({
    tracks: [] as LibraryTrackItem[],
    totalCount: 0,
    analyzedCount: 0,
    loading: false,
    scanning: false,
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
            Notify.create({
                message: `Esta pasta já está sendo escaneada no Tag (${conflict.folderName || conflict.path})`,
                color: 'warning',
                textColor: 'black',
                position: 'top-right',
                timeout: 3200,
            });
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

export function loadLibraryTracks() {
    const $1t = get1t();
    libraryState.loading = true;
    libraryState.error = null;
    $1t.send('libraryGetTracks', {
        query: '',
        onlyUnanalyzed: false,
        limit: 50000,
    });
}

let libRegistered = false;
export function registerLibraryEvents() {
    if (libRegistered) return;
    const $1t = get1t();
    $1t.onLibraryEvent = (json: any) => {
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
        } else if (json.action === 'libraryTracksResults' || json.action === 'libraryScanDone') {
            libraryState.loading = false;
            libraryState.scanning = false;
            libraryState.scanningRoots = [];
            if (json.ok && json.data) {
                libraryState.tracks = json.data.tracks || [];
                libraryState.totalCount = json.data.totalCount || 0;
                libraryState.analyzedCount = json.data.analyzedCount || 0;
            } else {
                libraryState.error = String(json.error || 'Library error');
            }
        }
    };
    libRegistered = true;
}
