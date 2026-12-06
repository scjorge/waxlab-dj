// The layout probe (ADR 001): what CLAUDE.md "Layout" says a dialog must never do (scroll
// sideways, oversized controls, leave the viewport), measured in the browser on an open dialog card.
import type { Locator } from '@playwright/test';

export type ViolationKind = 'overflow-x' | 'tall-control' | 'outside-viewport';

export interface Violation {
    kind: ViolationKind;
    /** A short CSS path of the element, from the card down */
    element: string;
    detail: string;
}

/** Measure `card` (the outermost element of an open dialog) and return what breaks the rules:
 *  - `overflow-x`: the card, or a scrolling element inside it, is wider inside than its box
 *    (the bug of commit 0e953ca: gutters' negative margins inside an `overflow-y: auto` body);
 *  - `tall-control`: a toggle segment taller than `--control-h` + 4 px, or a dense field taller
 *    than Quasar's dense 40 px + 4;
 *  - `outside-viewport`: the card doesn't fit in the window. */
export async function measureLayout(card: Locator): Promise<Violation[]> {
    return card.evaluate((root) => {
        const out: { kind: ViolationKind; element: string; detail: string }[] = [];
        const path = (el: Element) => {
            const parts: string[] = [];
            for (let e: Element | null = el; e && e !== root.parentElement; e = e.parentElement) {
                const cls = [...e.classList].filter((c) => !c.startsWith('q-focus')).slice(0, 2).join('.');
                parts.unshift(e.tagName.toLowerCase() + (cls ? '.' + cls : ''));
                if (parts.length >= 4) break;
            }
            return parts.join(' > ');
        };

        // Sideways overflow: the card itself, and every element that scrolls
        const scrolls = (el: Element) => {
            const x = getComputedStyle(el).overflowX;
            return x === 'auto' || x === 'scroll';
        };
        for (const el of [root, ...root.querySelectorAll('*')]) {
            if (el !== root && !scrolls(el)) continue;
            const h = el as HTMLElement;
            if (h.clientWidth > 0 && h.scrollWidth > h.clientWidth + 1) {
                out.push({ kind: 'overflow-x', element: path(el), detail: `scrollWidth ${h.scrollWidth} > clientWidth ${h.clientWidth}` });
            }
        }

        // Controls taller than expected: toggle segments against the token; dense fields against
        // Quasar's own dense height (40 px), which every dialog uses today (see the Phase 0 notes)
        const token = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--control-h')) || 32;
        const limits: [string, number][] = [['.q-btn-toggle .q-btn', token + 4], ['.q-field--dense .q-field__control', 40 + 4]];
        for (const [selector, max] of limits) {
            for (const el of root.querySelectorAll(selector)) {
                const h = el.getBoundingClientRect().height;
                if (h > max) out.push({ kind: 'tall-control', element: path(el), detail: `height ${Math.round(h)} > ${max}` });
            }
        }

        // The card inside the window
        const r = root.getBoundingClientRect();
        const vw = window.innerWidth, vh = window.innerHeight;
        if (r.left < -1 || r.top < -1 || r.right > vw + 1 || r.bottom > vh + 1) {
            out.push({
                kind: 'outside-viewport', element: path(root),
                detail: `card ${Math.round(r.left)},${Math.round(r.top)} ${Math.round(r.width)}×${Math.round(r.height)} in ${vw}×${vh}`,
            });
        }
        return out;
    });
}
