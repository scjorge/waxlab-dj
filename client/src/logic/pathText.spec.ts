import { describe, expect, it } from 'vitest';
import { tailPath } from './pathText';

describe('tailPath', () => {
    it('keeps the last parts of a long path, the file name included', () => {
        expect(tailPath('/Users/me/Music/waxlab/edits/Song.wav')).toBe('…/waxlab/edits/Song.wav');
    });

    it('returns a short path whole', () => {
        expect(tailPath('/edits/Song.wav')).toBe('/edits/Song.wav');
        expect(tailPath('a/b/c')).toBe('a/b/c');
    });

    it('reads Windows separators', () => {
        expect(tailPath('C:\\Users\\me\\Music\\Song.mp3', 2)).toBe('…/Music/Song.mp3');
    });

    it('takes the number of parts to keep', () => {
        expect(tailPath('/a/b/c/d', 1)).toBe('…/d');
        expect(tailPath('/a/b/c/d', 0)).toBe('/a/b/c/d');
    });
});
