// The small explorer beside the Tag and Edit screens (`SideExplorer.vue`, Edit's side explorer):
// what it lists and how its header reads. Both used to keep their own copy of this.
import type { ExplorerEntry } from '../scripts/explorer';
import type { LibraryTrackItem } from '../scripts/library';
import { filenameOf } from './editModel';

/** Besides folders, the side explorer lists the Library or the saved tracks */
export type SideView = 'none' | 'saved' | 'library';

/** The header: the special list's name, "Places" with no folder, or the folder's title */
export function sideHeaderLabel(view: SideView, tab: { path: string, title: string }, t: (key: string) => string): string {
    if (view === 'library') return t('nav.library');
    if (view === 'saved') return t('explorer.savedTracks');
    if (!tab.path) return t('exp.homePlaces');
    return tab.title || filenameOf(tab.path);
}

/** The Library (available tracks) or the saved tracks matching the filter, as path and label */
export function sideSpecialTracks(
    view: SideView,
    filter: string | null | undefined,
    library: LibraryTrackItem[],
    saved: unknown,
): { path: string; label: string }[] {
    const q = (filter || '').trim().toLowerCase();
    if (view === 'library') {
        return library
            .filter(item => {
                if (!item.available) return false;
                if (!q) return true;
                return (
                    item.title.toLowerCase().includes(q) ||
                    item.artist.toLowerCase().includes(q) ||
                    item.filename.toLowerCase().includes(q) ||
                    item.path.toLowerCase().includes(q)
                );
            })
            .map(item => ({
                path: item.path,
                label: item.artist && item.title ? `${item.artist} - ${item.title}` : filenameOf(item.path),
            }));
    }
    const list: string[] = Array.isArray(saved) ? saved : [];
    const filtered = q ? list.filter(p => filenameOf(p).toLowerCase().includes(q) || p.toLowerCase().includes(q)) : list;
    return filtered.map(p => ({ path: p, label: filenameOf(p) }));
}

/** A folder's entries matching the filter (only audio files and folders when `audioOnly`),
 *  folders first, then by name */
export function sideEntries(entries: ExplorerEntry[], filter: string | null | undefined, audioOnly: boolean): ExplorerEntry[] {
    const q = (filter || '').trim().toLowerCase();
    const list = entries.filter(entry => {
        if (!entry.dir && audioOnly && !entry.isAudio) return false;
        if (q && !entry.filename.toLowerCase().includes(q)) return false;
        return true;
    });
    return [...list].sort((a, b) => {
        if (a.dir !== b.dir) return a.dir ? -1 : 1;
        return a.filename.localeCompare(b.filename, undefined, { sensitivity: 'base' });
    });
}

/** The preview button of a row: pause or resume the track if it is the one loaded, else play it */
export function togglePreview(
    player: { path?: string, playing: boolean, play(): void, pause(): void, loadTrack(path: string): void },
    path: string,
) {
    if (player.path === path) {
        if (player.playing) player.pause();
        else player.play();
        return;
    }
    player.loadTrack(path);
    player.play();
}
