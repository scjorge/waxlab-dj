import { describe, expect, it, vi } from 'vitest';
import type { ExplorerEntry } from '../scripts/explorer';
import type { LibraryTrackItem } from '../scripts/library';
import { sideEntries, sideHeaderLabel, sideSpecialTracks, togglePreview } from './sideExplorer';

const t = (k: string) => `<${k}>`;
const entry = (filename: string, dir = false, isAudio = !dir) => ({ path: `/m/${filename}`, filename, dir, isAudio } as ExplorerEntry);
const track = (over: Partial<LibraryTrackItem>) => ({ available: true, title: '', artist: '', filename: 'x.mp3', path: '/m/x.mp3', ...over } as LibraryTrackItem);

describe('side explorer', () => {
    it('the header names the special list, Places, or the folder', () => {
        expect(sideHeaderLabel('library', { path: '/m', title: 'm' }, t)).toBe('<nav.library>');
        expect(sideHeaderLabel('saved', { path: '/m', title: 'm' }, t)).toBe('<explorer.savedTracks>');
        expect(sideHeaderLabel('none', { path: '', title: '' }, t)).toBe('<exp.homePlaces>');
        expect(sideHeaderLabel('none', { path: '/a/Music', title: '' }, t)).toBe('Music');
        expect(sideHeaderLabel('none', { path: '/a/Music', title: 'Tab' }, t)).toBe('Tab');
    });

    it('lists folders first, by name, and hides other files when audio only', () => {
        const list = [entry('b.mp3'), entry('cover.jpg', false, false), entry('Z', true), entry('a.flac')];
        expect(sideEntries(list, '', true).map(e => e.filename)).toEqual(['Z', 'a.flac', 'b.mp3']);
        expect(sideEntries(list, '', false).map(e => e.filename)).toEqual(['Z', 'a.flac', 'b.mp3', 'cover.jpg']);
        expect(sideEntries(list, ' B. ', false).map(e => e.filename)).toEqual(['b.mp3']);
    });

    it('sorts numbers the way people read them, like the Explorer panes', () => {
        const list = [entry('Track 10.mp3'), entry('Track 2.mp3'), entry('Track 1.mp3')];
        expect(sideEntries(list, '', true).map(e => e.filename)).toEqual(['Track 1.mp3', 'Track 2.mp3', 'Track 10.mp3']);
    });

    it('the Library shows available tracks matching the filter, labelled artist - title', () => {
        const lib = [
            track({ title: 'One', artist: 'Daft', path: '/m/1.mp3', filename: '1.mp3' }),
            track({ title: 'Two', artist: '', path: '/m/2.mp3', filename: '2.mp3' }),
            track({ title: 'Gone', artist: 'X', available: false }),
        ];
        expect(sideSpecialTracks('library', null, lib, [])).toEqual([
            { path: '/m/1.mp3', label: 'Daft - One' },
            { path: '/m/2.mp3', label: '2.mp3' },
        ]);
        expect(sideSpecialTracks('library', 'daft', lib, []).map(x => x.path)).toEqual(['/m/1.mp3']);
    });

    it('the saved tracks match by name or path, and a broken setting lists nothing', () => {
        const saved = ['/m/in/a.mp3', '/m/out/b.mp3'];
        expect(sideSpecialTracks('saved', 'OUT', [], saved)).toEqual([{ path: '/m/out/b.mp3', label: 'b.mp3' }]);
        expect(sideSpecialTracks('saved', '', [], undefined)).toEqual([]);
    });

    it('the preview pauses or resumes the loaded track and loads another', () => {
        const player = { path: '/a.mp3', playing: true, play: vi.fn(), pause: vi.fn(), loadTrack: vi.fn() };
        togglePreview(player, '/a.mp3');
        expect(player.pause).toHaveBeenCalled();
        player.playing = false;
        togglePreview(player, '/a.mp3');
        expect(player.play).toHaveBeenCalledTimes(1);
        togglePreview(player, '/b.mp3');
        expect(player.loadTrack).toHaveBeenCalledWith('/b.mp3');
        expect(player.play).toHaveBeenCalledTimes(2);
    });
});
