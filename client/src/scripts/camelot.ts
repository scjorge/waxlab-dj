import { CAMELOT_KEYS, KEY_COLORS, OPENKEY_KEYS } from './quicktag';

export const CAMELOT_NOTES_MINOR: Record<number, string> = {
    1: 'G#m', 2: 'Ebm', 3: 'Bbm', 4: 'Fm', 5: 'Cm', 6: 'Gm',
    7: 'Dm', 8: 'Am', 9: 'Em', 10: 'Bm', 11: 'F#m', 12: 'Dbm',
};

export const CAMELOT_NOTES_MAJOR: Record<number, string> = {
    1: 'B', 2: 'F#', 3: 'Db', 4: 'Ab', 5: 'Eb', 6: 'Bb',
    7: 'F', 8: 'C', 9: 'G', 10: 'D', 11: 'A', 12: 'E',
};

export const CAMELOT_WHEEL_DATA = Array.from({ length: 12 }, (_, i) => {
    const num = i + 1;
    const pad = String(num).padStart(2, '0');
    return {
        num,
        minor: `${num}A`,
        minorNote: CAMELOT_NOTES_MINOR[num],
        major: `${num}B`,
        majorNote: CAMELOT_NOTES_MAJOR[num],
        colorA: KEY_COLORS[`${pad}A`] || '#4b5563',
        colorB: KEY_COLORS[`${pad}B`] || '#4b5563',
    };
});

/** Parse a Camelot, Open Key (Traktor: 1m, 1d) or standard musical key into { num: 1..12, letter: 'A' | 'B' }. */
export function parseCamelot(k?: string): { num: number; letter: 'A' | 'B' } | null {
    if (!k) return null;
    const raw = k.trim();
    const mapped = CAMELOT_KEYS[raw.toUpperCase()] ?? OPENKEY_KEYS[raw.toLowerCase()] ?? raw;
    const m = /^0?(\d+)([AB])$/i.exec(mapped);
    if (!m) return null;
    const num = parseInt(m[1], 10);
    if (num < 1 || num > 12) return null;
    return { num, letter: m[2].toUpperCase() as 'A' | 'B' };
}

/** Transpose a Camelot/musical key by `semitones` along the Camelot wheel. */
export function transposeCamelot(k: string, semitones: number): string {
    const parsed = parseCamelot(k);
    if (!parsed) return k.trim();
    if (semitones === 0) return `${parsed.num}${parsed.letter}`;
    const shifted = (((parsed.num - 1 + semitones * 7) % 12) + 12) % 12 + 1;
    return `${shifted}${parsed.letter}`;
}

/** Shortest semitone shift (-5..+6; the tritone is +6) from `fromKey` to `toKey` on the Camelot wheel. */
export function semitonesBetweenCamelot(fromKey: string, toKey: string): number {
    const a = parseCamelot(fromKey);
    const b = parseCamelot(toKey);
    if (!a || !b) return 0;
    const steps = (((b.num - a.num) % 12) + 12) % 12;
    let st = (steps * 7) % 12;
    if (st > 6) st -= 12;
    return st;
}

/** Format a key as { camelot, note, label } (e.g. "8A · Am"). */
export function formatCamelotWithNote(k?: string): { camelot: string; note: string; label: string } {
    const p = parseCamelot(k);
    if (!p) {
        const raw = k?.trim() || '';
        return { camelot: raw, note: '', label: raw };
    }
    const camelot = `${p.num}${p.letter}`;
    const note = p.letter === 'A' ? CAMELOT_NOTES_MINOR[p.num] : CAMELOT_NOTES_MAJOR[p.num];
    return { camelot, note, label: `${camelot} · ${note}` };
}

export function camelotWedgePath(cx: number, cy: number, rIn: number, rOut: number, hourNum: number): string {
    const idx = hourNum % 12;
    const a0 = ((idx * 30 - 105) * Math.PI) / 180;
    const a1 = ((idx * 30 - 75) * Math.PI) / 180;
    const x0o = cx + rOut * Math.cos(a0);
    const y0o = cy + rOut * Math.sin(a0);
    const x1o = cx + rOut * Math.cos(a1);
    const y1o = cy + rOut * Math.sin(a1);
    const x1i = cx + rIn * Math.cos(a1);
    const y1i = cy + rIn * Math.sin(a1);
    const x0i = cx + rIn * Math.cos(a0);
    const y0i = cy + rIn * Math.sin(a0);
    return `M ${x0o.toFixed(2)} ${y0o.toFixed(2)} A ${rOut} ${rOut} 0 0 1 ${x1o.toFixed(2)} ${y1o.toFixed(2)} L ${x1i.toFixed(2)} ${y1i.toFixed(2)} A ${rIn} ${rIn} 0 0 0 ${x0i.toFixed(2)} ${y0i.toFixed(2)} Z`;
}

export function camelotLabelPos(cx: number, cy: number, r: number, hourNum: number): { x: number; y: number } {
    const idx = hourNum % 12;
    const a = ((idx * 30 - 90) * Math.PI) / 180;
    return { x: cx + r * Math.cos(a), y: cy + r * Math.sin(a) };
}
