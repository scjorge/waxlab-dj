// Backups (spec docs/specs/backups.md): the pure rules of a Backup destination in Export & Sync:
// a new one, what keeps it from being saved, the copies as the screen shows them, and the totals
// of a preview. The backend checks every folder again when saving and before each sync.
import type { Tone } from '../components/ui/tone';
import type { BackupCopyPreview, BackupCopyState, BackupOptions, DestinationView } from '../generated/protocol';

export function newBackup(reference = ''): BackupOptions {
    return { reference, copies: [''], compare: 'sizeDate', verify: true, permanent: false };
}

/** The last part of a folder's path (its name), for a new backup's name */
export function folderName(path: string): string {
    return path.replace(/[\\/]+$/, '').split(/[\\/]/).pop() ?? '';
}

export type BackupIssue = 'noReference' | 'noCopies' | 'copyIsReference' | 'sameCopy';

/** A folder as compared: `/` separators, no trailing one, letter case ignored (the backend is
 *  stricter on Linux, where case counts) */
function norm(p: string): string {
    return p.trim().replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();
}

/** One folder is the other or inside it */
export function overlaps(a: string, b: string): boolean {
    const [x, y] = [norm(a), norm(b)];
    return x === y || x.startsWith(`${y}/`) || y.startsWith(`${x}/`);
}

/** The copies filled in */
export function filledCopies(o: BackupOptions): string[] {
    return o.copies.map(c => c.trim()).filter(Boolean);
}

/** What keeps a backup from being saved */
export function backupIssues(o: BackupOptions): BackupIssue[] {
    const out: BackupIssue[] = [];
    if (!o.reference.trim()) out.push('noReference');
    const copies = filledCopies(o);
    if (copies.length === 0) out.push('noCopies');
    if (o.reference.trim() && copies.some(c => overlaps(c, o.reference))) out.push('copyIsReference');
    if (copies.some((c, i) => copies.slice(0, i).some(o2 => overlaps(o2, c)))) out.push('sameCopy');
    return out;
}

export const COPY_STATE_LOOK: Record<BackupCopyState, { icon: string; tone: Tone }> = {
    ready: { icon: 'mdi-check-circle', tone: 'ok' },
    new: { icon: 'mdi-circle-outline', tone: 'faint' },
    unplugged: { icon: 'mdi-usb-flash-drive-outline', tone: 'muted' },
    otherFolder: { icon: 'mdi-alert', tone: 'warn' },
};

/** What a preview would do in all the copies together */
export function previewTotals(copies: BackupCopyPreview[]) {
    const sum = (k: 'create' | 'update' | 'rename' | 'remove' | 'unchanged') => copies.reduce((n, c) => n + c[k], 0);
    return { create: sum('create'), update: sum('update'), rename: sum('rename'), remove: sum('remove'), unchanged: sum('unchanged') };
}

/** The copies that wait for the user's confirmation */
export function waitingCopies(copies: BackupCopyPreview[]): BackupCopyPreview[] {
    return copies.filter(c => c.confirm !== null);
}

/** Whether a preview changes nothing at all */
export function nothingToDo(c: BackupCopyPreview): boolean {
    return c.create + c.update + c.rename + c.remove === 0;
}

/** The readings of a backup's stat cards: files the last sync left in the copies, what it changed,
 *  what needs a look, and what the removed-files folders hold. Null before a first sync. */
export function backupStats(v: DestinationView): { files: number | null; changed: number | null; problems: number | null; removedFiles: number } {
    const removedFiles = v.copies.reduce((n, c) => n + c.removedFiles, 0);
    const s = v.last;
    if (!s) return { files: null, changed: null, problems: null, removedFiles };
    return {
        files: s.created + s.updated + s.unchanged,
        changed: s.created + s.updated + s.removed,
        problems: s.failed + s.problems.reduce((n, p) => n + (p.cause === 'needsConfirmation' ? p.count : 0), 0),
        removedFiles,
    };
}
