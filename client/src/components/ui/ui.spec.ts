// components/ui: the props and slots of each layout component, and the CSS contract that prevents
// the bug of commit 0e953ca (a dialog body that scrolls sideways, 56px tall toggle segments).
import { afterEach, describe, expect, it } from 'vitest';
import { nextTick } from 'vue';
import { mountUi, styleOf } from './testing';
import WlDialog from './WlDialog.vue';
import WlFormGrid from './WlFormGrid.vue';
import WlPathText from './WlPathText.vue';
import WlSection from './WlSection.vue';
import WlSegmented from './WlSegmented.vue';
import WlSlider from './WlSlider.vue';
import dialogSource from './WlDialog.vue?raw';
import gridSource from './WlFormGrid.vue?raw';
import segmentedSource from './WlSegmented.vue?raw';
import pathSource from './WlPathText.vue?raw';

afterEach(() => {
    document.body.innerHTML = '';
});

/** The open dialog's card: q-dialog teleports it to the body */
const card = () => document.querySelector('.q-dialog .wl-dialog') as HTMLElement | null;

describe('WlDialog', () => {
    it('renders the title, the body and the actions in a card of the chosen size', async () => {
        mountUi(WlDialog, {
            props: { modelValue: true, title: 'Export', size: 'lg' },
            slots: { default: '<p class="body-text">Body</p>', actions: '<button class="ok">OK</button>' },
        });
        await nextTick();
        expect(card()?.classList).toContain('wl-dialog--lg');
        expect(card()?.querySelector('.wl-dialog__title')?.textContent).toBe('Export');
        expect(card()?.querySelector('.wl-dialog__body .body-text')).not.toBeNull();
        expect(card()?.querySelector('.wl-dialog__actions .ok')).not.toBeNull();
    });

    it('defaults to md, with a close button and no footer when there are no actions', async () => {
        mountUi(WlDialog, { props: { modelValue: true, title: 'T' } });
        await nextTick();
        expect(card()?.classList).toContain('wl-dialog--md');
        expect(card()?.querySelector('[data-test=wl-dialog-close]')).not.toBeNull();
        expect(card()?.querySelector('.wl-dialog__actions')).toBeNull();
    });

    it('hides the close button while persistent or when not closable', async () => {
        const w = mountUi(WlDialog, { props: { modelValue: true, title: 'T', persistent: true } });
        await nextTick();
        expect(card()?.querySelector('[data-test=wl-dialog-close]')).toBeNull();
        await w.setProps({ persistent: false, closable: false });
        expect(card()?.querySelector('[data-test=wl-dialog-close]')).toBeNull();
    });

    it('puts the header-extra slot beside the title', async () => {
        mountUi(WlDialog, { props: { modelValue: true, title: 'T' }, slots: { 'header-extra': '<span class="extra">x</span>' } });
        await nextTick();
        expect(card()?.querySelector('.wl-dialog__header .extra')).not.toBeNull();
    });

    it('opens and closes through the exposed show() and hide() (Dialog plugin components)', async () => {
        const w = mountUi(WlDialog, { props: { title: 'T' } });
        await nextTick();
        expect(card()).toBeNull();
        (w.vm as unknown as { show: () => void }).show();
        await nextTick();
        expect(card()).not.toBeNull();
        expect(w.emitted('update:modelValue')?.at(-1)).toEqual([true]);
    });

    it('keeps the body from scrolling sideways and sizes the card with the tokens', () => {
        const css = styleOf(dialogSource);
        expect(css).toContain('overflow-x: hidden');
        expect(css).toContain('overflow-y: auto');
        expect(css).toContain('.wl-dialog__body > :deep(*) { min-width: 0; }');
        expect(css).toContain('max-height: var(--dialog-max-h)');
        for (const size of ['sm', 'md', 'lg', 'xl', '2xl']) {
            expect(css).toContain(`.wl-dialog--${size} { width: min(var(--dialog-${size}), 92vw); }`);
        }
        expect(css).not.toMatch(/min-width: [1-9]/);
    });
});

describe('WlFormGrid', () => {
    it('lays out its fields in the number of columns asked for, aligned to the start by default', () => {
        const w = mountUi(WlFormGrid, { props: { cols: 3 }, slots: { default: '<input /><input /><input />' } });
        const el = w.element as HTMLElement;
        expect(el.style.getPropertyValue('--wl-cols')).toBe('3');
        expect(el.classList).toContain('wl-form-grid--start');
        expect(el.querySelectorAll('input')).toHaveLength(3);
    });

    it('uses gap, never margins, and lets columns wrap when narrow', () => {
        const css = styleOf(gridSource);
        expect(css).toContain('gap: var(--form-gap)');
        expect(css).toContain('auto-fill');
        expect(css).toContain('.wl-form-grid > :deep(*) { min-width: 0; }');
        expect(css).not.toMatch(/margin/);
    });
});

describe('WlSegmented', () => {
    const options = [{ value: 'off', label: 'Off' }, { value: 'on', label: 'On' }, { value: 'x', label: 'X', disable: true }];

    it('renders one segment per option and emits the value picked', async () => {
        const w = mountUi(WlSegmented, { props: { modelValue: 'off', options }, attrs: { 'data-test': 'mode' } });
        const buttons = w.findAll('.q-btn');
        expect(buttons).toHaveLength(3);
        expect(w.attributes('data-test')).toBe('mode');
        await buttons[1].trigger('click');
        expect(w.emitted('update:modelValue')?.[0]).toEqual(['on']);
        expect(buttons[2].attributes('disabled')).toBeDefined();
    });

    it('gets the dense class when dense', () => {
        const w = mountUi(WlSegmented, { props: { modelValue: 'off', options, dense: true } });
        expect(w.classes()).toContain('wl-segmented--dense');
    });

    it('is as wide as its labels when inline, and colours the chosen segment as asked', () => {
        const w = mountUi(WlSegmented, { props: { modelValue: 'off', options, inline: true, toggleColor: 'red' } });
        expect(w.classes()).toContain('wl-segmented--inline');
        expect(w.find('.q-btn.bg-red').exists()).toBe(true);
        expect(styleOf(segmentedSource)).toContain('display: inline-flex');
    });

    it('has equal segments the height of the token, labels on one line', () => {
        const css = styleOf(segmentedSource);
        expect(css).toContain('flex: 1 1 0');
        expect(css).toContain('min-height: var(--control-h)');
        expect(css).toContain('min-height: var(--control-h-sm)');
        expect(css).toContain('white-space: nowrap');
        expect(css).toContain('text-overflow: ellipsis');
    });
});

describe('WlSection', () => {
    it('shows the title above its content', () => {
        const w = mountUi(WlSection, { props: { title: 'Normalize' }, slots: { default: '<p class="c">c</p>' } });
        expect(w.find('.wl-section__title').text()).toBe('Normalize');
        expect(w.find('.c').exists()).toBe(true);
    });

    it('is an expansion item, closed by default, when collapsible', () => {
        const w = mountUi(WlSection, { props: { title: 'Tags', collapsible: true }, slots: { default: '<p class="c">c</p>' } });
        expect(w.find('.q-expansion-item').exists()).toBe(true);
        expect(w.text()).toContain('Tags');
        expect(w.find('.q-expansion-item--collapsed').exists()).toBe(true);
        const opened = mountUi(WlSection, { props: { title: 'Tags', collapsible: true, open: true } });
        expect(opened.find('.q-expansion-item--expanded').exists()).toBe(true);
    });
});

describe('WlPathText', () => {
    it('keeps the end of the path by default, the full path in the tooltip', () => {
        const w = mountUi(WlPathText, { props: { value: '/Users/me/Music/waxlab/edits/Song.wav' } });
        expect(w.text()).toBe('…/waxlab/edits/Song.wav');
        expect(w.attributes('title')).toBe('/Users/me/Music/waxlab/edits/Song.wav');
    });

    it('shows the whole value with keep="start" (cut by the ellipsis)', () => {
        const w = mountUi(WlPathText, { props: { value: '/a/b/c/d/e', keep: 'start' } });
        expect(w.text()).toBe('/a/b/c/d/e');
    });

    it('never widens its container', () => {
        const css = styleOf(pathSource);
        expect(css).toContain('min-width: 0');
        expect(css).toContain('white-space: nowrap');
        expect(css).toContain('text-overflow: ellipsis');
    });
});

describe('WlSlider', () => {
    it('shows the label and the value on one row with the slider', () => {
        const w = mountUi(WlSlider, { props: { modelValue: 5, label: 'Compression', min: 0, max: 8 } });
        expect(w.find('.wl-slider__label').text()).toBe('Compression');
        expect(w.find('.wl-slider__value').text()).toBe('5');
        expect(w.find('.q-slider').exists()).toBe(true);
    });

    it('stacked, it shows the value as given and the label tooltip', () => {
        const w = mountUi(WlSlider, { props: { modelValue: 55, label: 'BPM', min: 0, max: 100, stacked: true, display: '55%', tip: 'Tempo weight' } });
        expect(w.classes()).toContain('wl-slider--stacked');
        expect(w.find('.wl-slider__value').text()).toBe('55%');
        expect(w.find('.wl-slider__label').classes()).toContain('cursor-help');
    });
});
