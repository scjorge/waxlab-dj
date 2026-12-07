import { describe, expect, it } from 'vitest';
import { barLevel, clampRatio, litBars, percentLabel, statValue, stepsRatio } from './uiDisplay';

describe('clampRatio and percentLabel', () => {
    it('clamps to 0..1 and treats NaN and infinities as 0', () => {
        expect(clampRatio(0.5)).toBe(0.5);
        expect(clampRatio(-1)).toBe(0);
        expect(clampRatio(3)).toBe(1);
        expect(clampRatio(NaN)).toBe(0);
        expect(clampRatio(Infinity)).toBe(0);
    });

    it('shows whole percents and never 100% before the end', () => {
        expect(percentLabel(0.4249)).toBe('42%');
        expect(percentLabel(0.999)).toBe('99%');
        expect(percentLabel(1)).toBe('100%');
        expect(percentLabel(7)).toBe('100%');
    });
});

describe('statValue', () => {
    it('formats numbers with the locale and keeps text', () => {
        expect(statValue(12345, 'en-US')).toBe('12,345');
        expect(statValue(12345, 'pt-BR')).toBe('12.345');
        expect(statValue('8A')).toBe('8A');
        expect(statValue(NaN)).toBe('—');
    });
});

describe('litBars and barLevel', () => {
    it('lights a share of the bars, rounded and clamped', () => {
        expect(litBars(7, 10, 10)).toBe(7);
        expect(litBars(3, 5, 10)).toBe(6);
        expect(litBars(12, 10, 10)).toBe(10);
        expect(litBars(-2, 10, 10)).toBe(0);
        expect(litBars(null, 10, 10)).toBe(0);
        expect(litBars(5, 0, 10)).toBe(0);
    });

    it('splits the meter into thirds', () => {
        expect([0, 2, 3, 5, 6, 9].map(i => barLevel(i, 10))).toEqual(['low', 'low', 'mid', 'mid', 'high', 'high']);
    });
});

describe('stepsRatio', () => {
    it('counts done and skipped steps whole and the active one half', () => {
        expect(stepsRatio([])).toBe(0);
        expect(stepsRatio([
            { label: 'a', state: 'done' },
            { label: 'b', state: 'skipped' },
            { label: 'c', state: 'active' },
            { label: 'd', state: 'pending' },
        ])).toBe(2.5 / 4);
        expect(stepsRatio([{ label: 'a', state: 'error' }])).toBe(0);
    });
});
