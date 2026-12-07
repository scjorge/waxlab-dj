// components/ui display components (redesign, ADR 005): what each renders from its props, the
// events it emits, and the accessibility attributes screen readers rely on.
import { afterEach, describe, expect, it, vi } from 'vitest';
import { computed } from 'vue';
import { mountUi } from './testing';
import WlCard from './WlCard.vue';
import WlChip from './WlChip.vue';
import WlEmptyState from './WlEmptyState.vue';
import WlEnergyMeter from './WlEnergyMeter.vue';
import WlIcon from './WlIcon.vue';
import WlKeyBadge from './WlKeyBadge.vue';
import WlProgress from './WlProgress.vue';
import WlSkeleton from './WlSkeleton.vue';
import WlStat from './WlStat.vue';
import WlSteps from './WlSteps.vue';
import WlTimeline from './WlTimeline.vue';

vi.mock('../../scripts/i18n', () => ({ useI18n: () => ({ t: (k: string) => k, locale: computed(() => 'en') }) }));

afterEach(() => {
    document.body.innerHTML = '';
});

describe('WlIcon', () => {
    it('takes a token size and a tone, and is decorative unless labelled', async () => {
        const w = mountUi(WlIcon, { props: { name: 'mdi-folder', size: 'lg', tone: 'accent' } });
        expect(w.classes()).toEqual(expect.arrayContaining(['wl-icon--lg', 'wl-tone-accent', 'wl-icon--toned']));
        expect(w.attributes('aria-hidden')).toBe('true');
        await w.setProps({ label: 'Folder' });
        expect(w.attributes('aria-label')).toBe('Folder');
        expect(w.attributes('aria-hidden')).toBeUndefined();
    });

    it('inherits the text colour without a tone', () => {
        const w = mountUi(WlIcon, { props: { name: 'mdi-folder' } });
        expect(w.classes()).toContain('wl-icon--md');
        expect(w.classes()).not.toContain('wl-icon--toned');
    });
});

describe('WlCard', () => {
    it('renders a header with the title, caption and extra slot, and the chosen variant', () => {
        const w = mountUi(WlCard, {
            props: { title: 'Destinations', caption: '2 synced', variant: 'hero', padding: 'lg' },
            slots: { default: '<p class="content">x</p>', extra: '<button class="act">+</button>' },
        });
        expect(w.classes()).toEqual(expect.arrayContaining(['wl-card--hero', 'wl-card--pad-lg']));
        expect(w.find('.wl-card__title').text()).toBe('Destinations');
        expect(w.find('.wl-card__caption').text()).toBe('2 synced');
        expect(w.find('.wl-card__extra .act').exists()).toBe(true);
        expect(w.find('.content').exists()).toBe(true);
    });

    it('has no header without a title or extra', () => {
        const w = mountUi(WlCard, { slots: { default: 'x' } });
        expect(w.find('.wl-card__header').exists()).toBe(false);
        expect(w.classes()).toContain('wl-card--default');
    });
});

describe('WlStat', () => {
    it('shows the label, the number with separators and the caption in its tone', () => {
        const w = mountUi(WlStat, { props: { label: 'Tracks', value: 12450, caption: 'synced', tone: 'ok' } });
        expect(w.find('.wl-stat__label').text()).toBe('Tracks');
        expect(w.find('.wl-stat__value').text()).toBe('12,450');
        expect(w.find('.wl-stat__caption').text()).toBe('synced');
        expect(w.classes()).toContain('wl-tone-ok');
    });
});

describe('WlProgress', () => {
    it('fills the bar to the clamped value and reports it to screen readers', () => {
        const w = mountUi(WlProgress, { props: { value: 0.425, label: 'Copying', showPercent: true } });
        expect(w.attributes('role')).toBe('progressbar');
        expect(w.attributes('aria-valuenow')).toBe('42');
        expect(w.find('.wl-progress__percent').text()).toBe('42%');
        expect(w.find<HTMLElement>('.wl-progress__fill').element.style.width).toBe('42.5%');
    });

    it('is indeterminate without a value', () => {
        const w = mountUi(WlProgress, { props: { value: null, showPercent: true } });
        expect(w.classes()).toContain('wl-progress--indeterminate');
        expect(w.attributes('aria-valuenow')).toBeUndefined();
        expect(w.find('.wl-progress__percent').exists()).toBe(false);
    });

    it('draws a ring in the ring variant', () => {
        const w = mountUi(WlProgress, { props: { value: 2, variant: 'ring' } });
        expect(w.find('.q-circular-progress').exists()).toBe(true);
        expect(w.attributes('aria-valuenow')).toBe('100');
    });
});

describe('WlSteps', () => {
    it('renders one step per phase in its state', () => {
        const w = mountUi(WlSteps, { props: { steps: [
            { label: 'Tracks', state: 'done' },
            { label: 'Playlists', state: 'active' },
            { label: 'Cleanup', state: 'pending' },
        ] } });
        const steps = w.findAll('.wl-steps__step');
        expect(steps.map(s => s.text())).toEqual(['Tracks', 'Playlists', 'Cleanup']);
        expect(steps[0].classes()).toContain('wl-steps__step--done');
        expect(steps[1].classes()).toContain('wl-steps__step--active');
    });
});

describe('WlChip', () => {
    it('is a plain span unless clickable', () => {
        const w = mountUi(WlChip, { props: { label: 'House' } });
        expect(w.element.tagName).toBe('SPAN');
        expect(w.find('[data-test=wl-chip-remove]').exists()).toBe(false);
    });

    it('as a filter: a pressed button that emits click', async () => {
        const w = mountUi(WlChip, { props: { label: '8A', clickable: true, selected: true } });
        expect(w.element.tagName).toBe('BUTTON');
        expect(w.attributes('aria-pressed')).toBe('true');
        expect(w.classes()).toContain('wl-chip--selected');
        await w.trigger('click');
        expect(w.emitted('click')).toHaveLength(1);
    });

    it('emits remove from its close button without clicking the chip', async () => {
        const w = mountUi(WlChip, { props: { label: 'Mood', clickable: true, removable: true } });
        await w.find('[data-test=wl-chip-remove]').trigger('click');
        expect(w.emitted('remove')).toHaveLength(1);
        expect(w.emitted('click')).toBeUndefined();
    });
});

describe('WlKeyBadge', () => {
    it('paints a key in its Camelot colour, in any notation', () => {
        for (const key of ['8A', '08A', 'Am', '1m']) {
            const w = mountUi(WlKeyBadge, { props: { value: key } });
            expect(w.text()).toBe(key);
            expect(w.attributes('style')).toMatch(/--key-color: #[0-9a-f]{6}/i);
            expect(w.classes()).not.toContain('wl-key-badge--unknown');
        }
    });

    it('gives a value that is not a key a neutral badge, and an empty one a dash', () => {
        const w = mountUi(WlKeyBadge, { props: { value: 'Xyz' } });
        expect(w.classes()).toContain('wl-key-badge--unknown');
        expect(w.attributes('style')).toBeUndefined();
        const empty = mountUi(WlKeyBadge, { props: { value: '' } });
        expect(empty.text()).toBe('—');
    });
});

describe('WlEnergyMeter', () => {
    it('lights the bars for the value, coloured by third', () => {
        const w = mountUi(WlEnergyMeter, { props: { value: 3, max: 5, label: 'Energy' } });
        const bars = w.findAll('.wl-energy__bar');
        expect(bars).toHaveLength(10);
        const lit = bars.filter(b => b.classes().some(c => /--(low|mid|high)$/.test(c)));
        expect(lit).toHaveLength(6);
        expect(bars[0].classes()).toContain('wl-energy__bar--low');
        expect(bars[5].classes()).toContain('wl-energy__bar--mid');
        expect(w.attributes('role')).toBe('meter');
        expect(w.attributes('aria-valuenow')).toBe('3');
    });

    it('lights nothing for an unknown energy', () => {
        const w = mountUi(WlEnergyMeter, { props: { value: null } });
        expect(w.findAll('.wl-energy__bar--low')).toHaveLength(0);
        expect(w.attributes('aria-valuenow')).toBeUndefined();
    });
});

describe('WlEmptyState', () => {
    it('shows the icon, title, text and actions', () => {
        const w = mountUi(WlEmptyState, {
            props: { icon: 'mdi-folder', title: 'Nothing here', text: 'Add a folder' },
            slots: { actions: '<button class="add">Add</button>' },
        });
        expect(w.find('.wl-empty__title').text()).toBe('Nothing here');
        expect(w.find('.wl-empty__text').text()).toBe('Add a folder');
        expect(w.find('.wl-empty__actions .add').exists()).toBe(true);
    });
});

describe('WlSkeleton', () => {
    it('renders the asked number of rows, busy for screen readers', () => {
        const w = mountUi(WlSkeleton, { props: { variant: 'rows', count: 4 } });
        expect(w.findAll('.wl-skeleton__item')).toHaveLength(4);
        expect(w.findAll('.wl-skeleton__art')).toHaveLength(4);
        expect(w.attributes('aria-busy')).toBe('true');
        const block = mountUi(WlSkeleton, { props: { variant: 'block' } });
        expect(block.find('.wl-skeleton__block').exists()).toBe(true);
    });
});

describe('WlTimeline', () => {
    it('lists the events with their tone, time and caption, faint by default', () => {
        const w = mountUi(WlTimeline, { props: { items: [
            { id: 1, title: 'Synced', time: '2 min ago', caption: '120 tracks', tone: 'ok' },
            { id: 2, title: 'Saved' },
        ] } });
        const items = w.findAll('.wl-timeline__item');
        expect(items[0].classes()).toContain('wl-tone-ok');
        expect(items[0].find('.wl-timeline__time').text()).toBe('2 min ago');
        expect(items[0].find('.wl-timeline__caption').text()).toBe('120 tracks');
        expect(items[1].classes()).toContain('wl-tone-faint');
        expect(items[1].find('.wl-timeline__time').exists()).toBe(false);
    });
});
