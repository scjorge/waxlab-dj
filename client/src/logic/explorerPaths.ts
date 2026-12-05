// Pure path helpers for the explorer pane (no DOM, no stores).
import type { ExplorerEntry } from '../scripts/explorer';

export function normalizePath(p?: string): string {
    return (p || '').replace(/[/\\]+$/, '');
}

export function parentDirOf(p: string): string {
    const clean = normalizePath(p);
    if (/^[A-Za-z]:$/.test(clean)) return `${clean}\\`;
    const idx = Math.max(clean.lastIndexOf('/'), clean.lastIndexOf('\\'));
    const parent = idx <= 0 ? '/' : clean.slice(0, idx);
    return /^[A-Za-z]:$/.test(parent) ? `${parent}\\` : parent;
}

export interface Crumb { label: string; path: string }

export function breadcrumbsOf(p: string): Crumb[] {
    if (!p) return [];
    const isWin = /^[A-Za-z]:/.test(p);
    const parts = p.split(/[/\\]/).filter(Boolean);
    const out: Crumb[] = [];
    if (!isWin) out.push({ label: '/', path: '/' });
    let acc = '';
    for (let i = 0; i < parts.length; i++) {
        if (isWin && i === 0) {
            acc = `${parts[0]}\\`;
        } else {
            acc = acc.endsWith('/') || acc.endsWith('\\') ? `${acc}${parts[i]}` : `${acc}/${parts[i]}`;
        }
        out.push({ label: parts[i], path: acc });
    }
    return out;
}

/** What dropping `paths` on `destDir` should do: nothing, or a copy/move. */
export function dropDecision(paths: string[], destDir: string, mode: 'copy' | 'move'): 'none' | 'transfer' {
    if (!paths.length || !destDir) return 'none';
    const dest = normalizePath(destDir);
    // Both sides normalized the same way, so a drive root ("C:\") matches its children's parent (R-039)
    const isNoopMove = mode === 'move' && paths.every(p => normalizePath(parentDirOf(p)) === dest);
    const isSelfDrop = paths.some(p => dest === p || dest.startsWith(`${p}/`) || dest.startsWith(`${p}\\`));
    return isNoopMove || isSelfDrop ? 'none' : 'transfer';
}

export function entryIcon(item: ExplorerEntry): string {
    if (item.dir) return 'mdi-folder';
    if (item.playlist) return 'mdi-playlist-music';
    if (item.isAudio) return 'mdi-music-note';
    return 'mdi-file-outline';
}

export function entryColor(item: ExplorerEntry): string {
    if (item.dir) return 'primary';
    if (item.playlist) return 'cyan-4';
    if (item.isAudio) return 'grey-3';
    return 'grey-6';
}
