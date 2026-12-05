import { describe, expect, it, vi } from 'vitest';
import { dispatch, storeEvents } from './connection';
import { events } from '../scripts/events';

describe('dispatch', () => {
    it('stores_get_a_message_before_the_screens', () => {
        const order: string[] = [];
        const offScreen = events.on('log', () => order.push('screen'));
        const offStore = storeEvents.on('log', () => order.push('store'));
        dispatch({ action: 'log', log: 'x' } as any);
        offScreen();
        offStore();
        expect(order).toEqual(['store', 'screen']);
    });

    it('a_message_nobody_listens_to_is_logged', () => {
        const log = vi.spyOn(console, 'log').mockImplementation(() => {});
        dispatch({ action: 'log', log: 'x' } as any);
        expect(log).toHaveBeenCalledWith('Unhandled server message: log');
        log.mockRestore();
    });
});
