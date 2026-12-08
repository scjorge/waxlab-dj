import { describe, expect, it } from 'vitest';
import { addedFolderId, keptSelection, legacyFoldersPayload, projectsInFolder } from './editFolders';
import type { EditProjectSummary } from '../generated/protocol';

const project = (id: string, folderId: string | null): EditProjectSummary => ({
    id, name: id, copyAudio: false, createdAt: 0, updatedAt: 0, trackCount: 0, clipCount: 0, folderId,
});

describe('editFolders', () => {
    it('turns the old localStorage value into the import payload', () => {
        const raw = JSON.stringify({ folders: [{ id: 'f1', name: 'Sets' }, { id: 2 }], map: { p1: 'f1', p2: 3 } });
        expect(legacyFoldersPayload(raw)).toEqual({ folders: [{ id: 'f1', name: 'Sets' }], projects: { p1: 'f1' } });
    });

    it('sends nothing for no value, bad JSON or no folders', () => {
        expect(legacyFoldersPayload(null)).toBeNull();
        expect(legacyFoldersPayload('{ nope')).toBeNull();
        expect(legacyFoldersPayload(JSON.stringify({ folders: [], map: { p: 'f' } }))).toBeNull();
        expect(legacyFoldersPayload('"text"')).toBeNull();
    });

    it('keeps the selection while its folder exists', () => {
        const folders = [{ id: 'f1', name: 'A' }];
        expect(keptSelection('f1', folders)).toBe('f1');
        expect(keptSelection('gone', folders)).toBe('all');
        expect(keptSelection('none', [])).toBe('none');
    });

    it('finds the folder just created', () => {
        const a = { id: 'a', name: 'A' };
        const b = { id: 'b', name: 'B' };
        expect(addedFolderId([a], [a, b])).toBe('b');
        expect(addedFolderId([a], [a])).toBeNull();
    });

    it('filters the projects by folder', () => {
        const list = [project('p1', 'f1'), project('p2', null)];
        expect(projectsInFolder(list, 'all').map(p => p.id)).toEqual(['p1', 'p2']);
        expect(projectsInFolder(list, 'none').map(p => p.id)).toEqual(['p2']);
        expect(projectsInFolder(list, 'f1').map(p => p.id)).toEqual(['p1']);
    });
});
