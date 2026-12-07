// Pure rules behind the display components of components/ui (WlProgress, WlStat, WlEnergyMeter,
// WlSteps): how a value becomes a width, a label or a number of lit bars.

/** A progress value as a ratio in 0..1: NaN, negatives and values over 1 are clamped */
export function clampRatio(value: number): number {
    if (!Number.isFinite(value)) return 0;
    return Math.min(1, Math.max(0, value));
}

/** "42%" for 0.4249; whole percents, never over 100 */
export function percentLabel(value: number): string {
    return `${Math.floor(clampRatio(value) * 100)}%`;
}

/** A stat's value as shown: numbers with the locale's separators, text as it is */
export function statValue(value: number | string, locale?: string): string {
    if (typeof value === 'string') return value;
    if (!Number.isFinite(value)) return '—';
    return value.toLocaleString(locale);
}

/** How many of `bars` bars an energy `value` on a 0..`max` scale lights (rounded, clamped) */
export function litBars(value: number | null | undefined, max: number, bars: number): number {
    if (value == null || !Number.isFinite(value) || max <= 0 || bars <= 0) return 0;
    return Math.round(clampRatio(value / max) * bars);
}

/** The level of a lit bar, low / mid / high by its third of the meter (for its colour) */
export function barLevel(index: number, bars: number): 'low' | 'mid' | 'high' {
    const r = (index + 1) / bars;
    if (r <= 1 / 3) return 'low';
    if (r <= 2 / 3) return 'mid';
    return 'high';
}

export type StepState = 'done' | 'active' | 'pending' | 'error' | 'skipped';

export interface Step {
    label: string;
    state: StepState;
}

/** The steps' overall progress: done and skipped count whole, the active one half */
export function stepsRatio(steps: Step[]): number {
    if (!steps.length) return 0;
    const sum = steps.reduce((n, s) => n + (s.state === 'done' || s.state === 'skipped' ? 1 : s.state === 'active' ? 0.5 : 0), 0);
    return sum / steps.length;
}
