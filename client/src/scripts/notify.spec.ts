import { describe, expect, it, vi } from 'vitest';

const created: unknown[] = [];
vi.mock('quasar', () => ({ Notify: { create: (o: unknown) => created.push(o) } }));
const { notify, notifyConfig, NOTIFY_POSITION } = await import('./notify');

describe('notifications', () => {
    it('every one shows in the same place, for Quasar default time unless told', () => {
        expect(notifyConfig('Saved')).toEqual({ message: 'Saved', position: NOTIFY_POSITION, timeout: 5000 });
        notify('Done', { tone: 'success', timeout: 3000 });
        expect(created.at(-1)).toEqual({
            message: 'Done', color: 'positive', textColor: 'black', position: NOTIFY_POSITION, timeout: 3000,
        });
    });

    it('a banner about the whole app shows on top', () => {
        expect(notifyConfig('Reload', { tone: 'warning', banner: true, timeout: 0 }).position).toBe('top');
    });

    it('actions take the text colour of the tone unless given one', () => {
        const run = () => {};
        const c = notifyConfig('Busy', { tone: 'warning', actions: [{ label: 'Log', handler: run }, { label: 'Show', color: 'primary' }] });
        expect(c.actions).toEqual([{ color: 'black', label: 'Log', handler: run }, { color: 'primary', label: 'Show' }]);
        expect(notifyConfig('x', { tone: 'neutral', actions: [{ label: 'Log' }] }).actions?.[0].color).toBe('white');
    });

    it('caption, icon and progress only when asked', () => {
        const c = notifyConfig('Update', { tone: 'dark', icon: 'mdi-update', progress: true, caption: 'v2' });
        expect(c).toMatchObject({ color: 'dark', textColor: 'white', icon: 'mdi-update', progress: true, caption: 'v2' });
        expect(notifyConfig('x')).not.toHaveProperty('icon');
    });
});
