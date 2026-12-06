import { describe, expect, it } from 'vitest';
import { formatCamelotWithNote, parseCamelot, semitonesBetweenCamelot, transposeCamelot } from './camelot';

describe('parseCamelot', () => {
    it('accepts Camelot notation with optional zero padding and any case', () => {
        expect(parseCamelot('8A')).toEqual({ num: 8, letter: 'A' });
        expect(parseCamelot('08a')).toEqual({ num: 8, letter: 'A' });
        expect(parseCamelot(' 12B ')).toEqual({ num: 12, letter: 'B' });
    });

    it('accepts Open Key notation (Traktor): 1m is A minor (8A), 1d C major (8B)', () => {
        expect(parseCamelot('1m')).toEqual({ num: 8, letter: 'A' });
        expect(parseCamelot('1d')).toEqual({ num: 8, letter: 'B' });
        expect(parseCamelot(' 12M ')).toEqual({ num: 7, letter: 'A' });
        expect(parseCamelot('5d')).toEqual({ num: 12, letter: 'B' });
    });

    it('accepts musical keys', () => {
        expect(parseCamelot('Am')).toEqual({ num: 8, letter: 'A' });
        expect(parseCamelot('Db')).toEqual({ num: 3, letter: 'B' });
    });

    it('rejects empty and out of range keys', () => {
        expect(parseCamelot(undefined)).toBeNull();
        expect(parseCamelot('')).toBeNull();
        expect(parseCamelot('13A')).toBeNull();
        expect(parseCamelot('0B')).toBeNull();
        expect(parseCamelot('hello')).toBeNull();
    });
});

describe('transposeCamelot', () => {
    it('moves 7 wheel steps per semitone', () => {
        // Am (8A) + 1 semitone = Bbm (3A)
        expect(transposeCamelot('8A', 1)).toBe('3A');
        expect(transposeCamelot('8A', 0)).toBe('8A');
        expect(transposeCamelot('8B', 12)).toBe('8B');
    });

    it('returns unparseable keys untouched', () => {
        expect(transposeCamelot(' ??? ', 3)).toBe('???');
    });
});

describe('semitonesBetweenCamelot', () => {
    it('is the inverse of transposeCamelot for every key and shift', () => {
        for (let num = 1; num <= 12; num++) {
            for (const letter of ['A', 'B']) {
                const key = `${num}${letter}`;
                for (let s = -5; s <= 6; s++) {
                    expect(semitonesBetweenCamelot(key, transposeCamelot(key, s))).toBe(s);
                }
            }
        }
    });
});

describe('formatCamelotWithNote', () => {
    it('labels minor and major keys', () => {
        expect(formatCamelotWithNote('8A').label).toBe('8A · Am');
        expect(formatCamelotWithNote('8B').label).toBe('8B · C');
    });
});
