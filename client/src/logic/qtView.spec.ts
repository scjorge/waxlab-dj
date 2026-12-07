import { describe, expect, it, vi } from 'vitest';
import type { QTTrack } from '../scripts/quicktag';

vi.mock('../scripts/onetagger', () => ({ get1t: () => ({}) }));
const { countPending, matchesQtSearch, qtPlace, sortQtTracks } = await import('./qtView');

function track(p: Partial<QTTrack> & { path: string }): QTTrack {
    return {
        title: '', artists: [], genres: [], format: 'mp3', tags: {}, bpm: null, key: null, year: null, mood: undefined,
        getAllCustom: () => [],
        ...p,
    } as unknown as QTTrack;
}

describe('Tag view list', () => {
    /// R-038: sorting by title compared case-sensitively ("apple" after "Zebra"), unlike artist and genre
    it('r038_sorting_by_title_ignores_case', () => {
        const list = [track({ path: '1', title: 'Zebra' }), track({ path: '2', title: 'apple' }), track({ path: '3', title: 'Mango' })];
        expect(sortQtTracks(list, 'title', false).map(t => t.title)).toEqual(['apple', 'Mango', 'Zebra']);
        expect(sortQtTracks(list, 'title', true).map(t => t.title)).toEqual(['Zebra', 'Mango', 'apple']);
    });

    it('numeric_columns_sort_as_numbers_and_missing_is_zero', () => {
        const list = [track({ path: 'a', duration: 100000 } as any), track({ path: 'b' }), track({ path: 'c', duration: 9000 } as any)];
        expect(sortQtTracks(list, 'duration', false).map(t => t.path)).toEqual(['b', 'c', 'a']);
    });

    it('artists_and_genres_sort_by_their_joined_text', () => {
        const list = [track({ path: 'a', artists: ['beta'] }), track({ path: 'b', artists: ['Alpha', 'Zed'] })];
        expect(sortQtTracks(list, 'artist', false).map(t => t.path)).toEqual(['b', 'a']);
    });

    it('search_looks_at_title_path_artists_genres_and_numbers', () => {
        const t = track({ path: '/m/x.flac', title: 'Night Drive', artists: ['Kavinsky'], genres: ['Synthwave'], bpm: 122 });
        for (const q of ['night', 'x.flac', 'kavin', 'synth', '122', 'MP3']) {
            expect(matchesQtSearch(t, q)).toBe(true);
        }
        expect(matchesQtSearch(t, 'house')).toBe(false);
    });

    it('pending_counts', () => {
        const list = [
            track({ path: 'a', genres: ['House'], bpm: 120, key: '8A' }),
            track({ path: 'b', genres: [' '], bpm: 0, key: '' }),
        ];
        expect(countPending(list, new Set(['a']))).toEqual({ notAnalyzed: 1, noGenre: 1, noBpm: 1, noKey: 1 });
    });
});

describe('qtPlace', () => {
    it('names the library, the saved tracks and a playlist', () => {
        expect(qtPlace('__library__')).toEqual({ kind: 'library' });
        expect(qtPlace('__saved__')).toEqual({ kind: 'saved' });
        expect(qtPlace('__playlist__:42', 'Warmup')).toEqual({ kind: 'playlist', name: 'Warmup' });
        expect(qtPlace('')).toEqual({ kind: 'none' });
    });
    it('names a folder by its last part, on every OS', () => {
        expect(qtPlace('/Users/dj/Music/House/')).toEqual({ kind: 'folder', name: 'House', path: '/Users/dj/Music/House/' });
        expect(qtPlace('C:\\Music\\Techno')).toMatchObject({ name: 'Techno' });
        expect(qtPlace('/')).toMatchObject({ kind: 'folder', name: '/' });
    });
});
