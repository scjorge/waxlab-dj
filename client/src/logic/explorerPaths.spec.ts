import { describe, expect, it } from 'vitest';
import { breadcrumbsOf, dropDecision, entryColor, entryIcon, normalizePath, parentDirOf } from './explorerPaths';

describe('explorerPaths', () => {
    it('normalizes trailing separators', () => {
        expect(normalizePath('/a/b/')).toBe('/a/b');
        expect(normalizePath('C:\\x\\\\')).toBe('C:\\x');
        expect(normalizePath(undefined)).toBe('');
    });

    it('finds the parent directory on unix and windows', () => {
        expect(parentDirOf('/music/a.mp3')).toBe('/music');
        expect(parentDirOf('/a.mp3')).toBe('/');
        expect(parentDirOf('C:\\music\\a.mp3')).toBe('C:\\music');
        expect(parentDirOf('C:\\a.mp3')).toBe('C:\\');
    });

    it('builds breadcrumbs', () => {
        expect(breadcrumbsOf('/a/b')).toEqual([
            { label: '/', path: '/' },
            { label: 'a', path: '/a' },
            { label: 'b', path: '/a/b' },
        ]);
        expect(breadcrumbsOf('C:\\a')).toEqual([
            { label: 'C:', path: 'C:\\' },
            { label: 'a', path: 'C:\\a' },
        ]);
        expect(breadcrumbsOf('')).toEqual([]);
    });

    it('decides what a drop does', () => {
        expect(dropDecision(['/m/a.mp3'], '/other', 'move')).toBe('transfer');
        expect(dropDecision(['/m/a.mp3'], '/m', 'move')).toBe('none');
        expect(dropDecision(['/m/a.mp3'], '/m/', 'move')).toBe('none');
        expect(dropDecision(['/m/a.mp3'], '/m', 'copy')).toBe('transfer');
        expect(dropDecision(['/m/dir'], '/m/dir/sub', 'move')).toBe('none');
        expect(dropDecision(['/m/dir'], '/m/dir', 'copy')).toBe('none');
        expect(dropDecision([], '/x', 'move')).toBe('none');
        expect(dropDecision(['/m/a.mp3'], '', 'move')).toBe('none');
    });

    it('r039_moving_into_its_own_windows_drive_root_is_a_noop', () => {
        expect(dropDecision(['C:\\a.mp3'], 'C:\\', 'move')).toBe('none');
        expect(dropDecision(['C:\\dir'], 'C:\\dir\\sub', 'move')).toBe('none');
    });

    it('picks icon and color by entry kind', () => {
        expect(entryIcon({ dir: true } as any)).toBe('mdi-folder');
        expect(entryIcon({ isAudio: true } as any)).toBe('mdi-music-note');
        expect(entryColor({ playlist: true } as any)).toBe('cyan-4');
        expect(entryColor({} as any)).toBe('grey-6');
    });
});
