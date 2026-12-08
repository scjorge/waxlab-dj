import { describe, expect, it } from 'vitest';
import type { BackupCopyPreview, DestinationView } from '../generated/protocol';
import { backupIssues, backupStats, filledCopies, folderName, newBackup, nothingToDo, overlaps, previewTotals, waitingCopies } from './backup';

const preview = (over: Partial<BackupCopyPreview>): BackupCopyPreview => ({
    path: '/usb', state: 'ready', confirm: null, create: 0, update: 0, rename: 0, remove: 0, unchanged: 0,
    collisions: 0, samples: [], error: null, ...over,
});

describe('backup', () => {
    it('a new backup has one empty copy, compares by size and date and verifies', () => {
        expect(newBackup('/music')).toEqual({ reference: '/music', copies: [''], compare: 'sizeDate', verify: true, permanent: false });
    });

    it('needs a reference and a copy apart from it and from each other', () => {
        expect(backupIssues(newBackup())).toEqual(['noReference', 'noCopies']);
        expect(backupIssues({ ...newBackup('/m'), copies: ['/usb', ' '] })).toEqual([]);
        expect(backupIssues({ ...newBackup('/m'), copies: ['/m/sub'] })).toEqual(['copyIsReference']);
        expect(backupIssues({ ...newBackup('/m/sub'), copies: ['/M'] })).toEqual(['copyIsReference']);
        expect(backupIssues({ ...newBackup('/m'), copies: ['/usb', '/usb/inner/'] })).toEqual(['sameCopy']);
        expect(filledCopies({ ...newBackup(), copies: [' /a ', '', '/b'] })).toEqual(['/a', '/b']);
    });

    it('names a folder by its last part', () => {
        expect(folderName('/Volumes/USB/Music/')).toBe('Music');
        expect(folderName('C:\\DJ\\Sets')).toBe('Sets');
    });

    it('tells nested folders apart from folders with the same start', () => {
        expect(overlaps('C:\\Music', 'c:/music/')).toBe(true);
        expect(overlaps('/music', '/music2')).toBe(false);
    });

    it('adds up a preview and finds the copies that wait for confirmation', () => {
        const copies = [preview({ create: 2, remove: 1, confirm: 'firstSync' }), preview({ update: 3, unchanged: 5 })];
        expect(previewTotals(copies)).toEqual({ create: 2, update: 3, rename: 0, remove: 1, unchanged: 5 });
        expect(waitingCopies(copies).map(c => c.confirm)).toEqual(['firstSync']);
        expect(nothingToDo(preview({ unchanged: 9 }))).toBe(true);
        expect(nothingToDo(preview({ rename: 1 }))).toBe(false);
    });

    it('reads the stat cards from the last sync and the removed-files folders', () => {
        const copy = { path: '/usb', state: 'ready' as const, removedBytes: 10, removedFiles: 2 };
        const v = { copies: [copy, { ...copy, removedFiles: 1 }], last: null } as unknown as DestinationView;
        expect(backupStats(v)).toEqual({ files: null, changed: null, problems: null, removedFiles: 3 });
        const last = {
            created: 1, updated: 2, removed: 3, unchanged: 4, failed: 1,
            problems: [{ cause: 'needsConfirmation', count: 1, example: null }, { cause: 'writeFailed', count: 1, example: null }],
        };
        expect(backupStats({ ...v, last } as unknown as DestinationView)).toEqual({ files: 7, changed: 6, problems: 2, removedFiles: 3 });
    });
});
