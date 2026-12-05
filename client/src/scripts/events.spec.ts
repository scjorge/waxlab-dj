import { describe, expect, it } from 'vitest';
import { EventBus, type ServerEvent } from './protocol';

const ev = (action: string, extra: object = {}) => ({ action, ...extra }) as unknown as ServerEvent;

describe('EventBus (6.1)', () => {
    /// R-036: two screens listening to the same message both get it. With the single-slot
    /// `$1t.onAppUpdateEvent = …` hook, starting an update from Settings took the update status
    /// away from the window's update dialog for good.
    it('r036_every_listener_gets_the_message', () => {
        const bus = new EventBus();
        const got: string[] = [];
        bus.on('appUpdateStatus', () => got.push('app'));
        bus.on('appUpdateStatus', () => got.push('settings'));
        expect(bus.emit(ev('appUpdateStatus', { status: 'downloading' }))).toBe(2);
        expect(got).toEqual(['app', 'settings']);
    });

    it('stopping one listener leaves the others', () => {
        const bus = new EventBus();
        const got: string[] = [];
        const offDialog = bus.onPrefix('similarity', () => got.push('dialog'));
        bus.onPrefix('similarity', () => got.push('analyzer'));
        offDialog();
        bus.emit(ev('similarityStats'));
        expect(got).toEqual(['analyzer']);
    });

    it('prefix and exact listeners both run; nothing listening counts zero', () => {
        const bus = new EventBus();
        let n = 0;
        bus.on('renamerDone', () => n++);
        bus.onPrefix('renamer', () => n++);
        expect(bus.emit(ev('renamerDone'))).toBe(2);
        expect(n).toBe(2);
        expect(bus.emit(ev('loudnessDone'))).toBe(0);
    });

    it('a listener that stops itself while called does not break the others', () => {
        const bus = new EventBus();
        const got: string[] = [];
        const off = bus.on('analyzerDone', () => { got.push('once'); off(); });
        bus.on('analyzerDone', () => got.push('always'));
        bus.emit(ev('analyzerDone'));
        bus.emit(ev('analyzerDone'));
        expect(got).toEqual(['once', 'always', 'always']);
    });

    it('the same function subscribed twice is called twice and stops one at a time', () => {
        const bus = new EventBus();
        let n = 0;
        const f = () => n++;
        const off1 = bus.on('log', f);
        bus.on('log', f);
        off1();
        bus.emit(ev('log'));
        expect(n).toBe(1);
    });

    it('a listener that throws does not take the message from the others', () => {
        const bus = new EventBus();
        const got: string[] = [];
        const err = console.error;
        console.error = () => {};
        bus.on('notify', () => { throw new Error('broken screen'); });
        bus.on('notify', () => got.push('ok'));
        bus.emit(ev('notify', { message: 'x' }));
        console.error = err;
        expect(got).toEqual(['ok']);
    });
});
