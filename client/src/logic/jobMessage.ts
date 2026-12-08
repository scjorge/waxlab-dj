// The message of a background job's log row, worded for the user. A sync writes its rows as data
// (an ExportNote, JSON in `message`) so each says why in the user's language; other tools, and
// rows written before, keep their plain text.
import type { ExportNote } from '../generated/protocol';

type Translate = (key: string, params?: Record<string, string | number>) => string;
/** Words for a disk error: by its code when known (backendError), else its text */
type DiskError = (e: { message: string; code?: string; params?: Record<string, string> }) => string;

/** The note a message holds, or null for plain text */
export function parseNote(message: string | null | undefined): ExportNote | null {
    if (!message || !message.startsWith('{"note":')) return null;
    try {
        const v: unknown = JSON.parse(message);
        return v && typeof v === 'object' && 'note' in v ? (v as ExportNote) : null;
    } catch {
        return null;
    }
}

/** Words for a note */
export function noteText(n: ExportNote, t: Translate, err: DiskError): string {
    const k = (key: string, params?: Record<string, string | number>) => t(`export.note.${key}`, params);
    switch (n.note) {
        case 'playlist': {
            const parts = [k(`playlist.${n.change}`, { n: n.tracks })];
            if (n.musicLists !== null) parts.push(k('musicLists', { n: n.musicLists }));
            if (n.notInMusic > 0) parts.push(k('notInMusic', { n: n.notInMusic }));
            return parts.join(' · ');
        }
        case 'm3u': {
            const parts = [k(`m3u.${n.change}`)];
            if (n.missing > 0) parts.push(k('missing', { n: n.missing }));
            return parts.join(' · ');
        }
        case 'formatNotInMusic': return k('formatNotInMusic', { format: n.format });
        case 'backupCopied': return k(`backupCopied.${n.change}`);
        case 'backupRemoved': return k(`backupRemoved.${n.to}`);
        case 'backupConfirm': return k(`backupConfirm.${n.reason}`);
        case 'backupRemovalsHeld': return k('backupRemovalsHeld', { n: n.count });
        case 'trashed': return k(`trashed.${n.why}`);
        case 'leftEdited': return k(`leftEdited.${n.why}`);
        case 'music': {
            const reason = k(`music.${n.kind}`, { detail: n.detail });
            return n.refresh ? k('tagsNotRefreshed', { reason }) : reason;
        }
        case 'failed': return err({ message: n.error, code: n.code ?? undefined, params: n.params });
        default: return k(n.note);
    }
}

/** A log row's message as the user reads it */
export function jobMessage(message: string | null | undefined, t: Translate, err: DiskError): string {
    const note = parseNote(message);
    return note ? noteText(note, t, err) : (message ?? '');
}
