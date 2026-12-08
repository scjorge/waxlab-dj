import { describe, expect, it } from 'vitest';
import { itemAtRow, movedRowOrder, orderFromRows, reorderStartRow, rowsMatchPlaylist } from './qtPlaylistEdit';

const items = [
    { itemId: 'a', path: '/m/a.mp3', available: true },
    { itemId: 'x', path: '/m/gone.mp3', available: false },
    { itemId: 'b', path: '/m/b.mp3', available: true },
    { itemId: 'a2', path: '/m/a.mp3', available: true },
];
const rows = ['/m/a.mp3', '/m/b.mp3', '/m/a.mp3'];

describe('qtPlaylistEdit', () => {
    it('matches the rows to the available items in order', () => {
        expect(rowsMatchPlaylist(items, rows)).toBe(true);
        expect(rowsMatchPlaylist(items, ['/m/b.mp3', '/m/a.mp3', '/m/a.mp3'])).toBe(false);
        expect(rowsMatchPlaylist(items, rows.slice(1))).toBe(false);
    });

    it('finds the item of a row, telling a track listed twice apart', () => {
        expect(itemAtRow(items, 0, '/m/a.mp3')?.itemId).toBe('a');
        expect(itemAtRow(items, 2, '/m/a.mp3')?.itemId).toBe('a2');
        expect(itemAtRow(items, 1, '/m/a.mp3')).toBeNull();
    });

    it('reorders the playlist from a row order, the missing item keeping its slot', () => {
        expect(orderFromRows(items, [2, 0, 1])).toEqual(['a2', 'x', 'a', 'b']);
        expect(orderFromRows(items, [0, 1, 2])).toEqual(['a', 'x', 'b', 'a2']);
    });

    it('refuses an order that is not one of every row', () => {
        expect(orderFromRows(items, [0, 1])).toBeNull();
        expect(orderFromRows(items, [0, 0, 1])).toBeNull();
        expect(orderFromRows(items, [0, 1, 3])).toBeNull();
    });

    it('moves a row, clamped to the list', () => {
        expect(movedRowOrder(4, 0, 2)).toEqual([1, 2, 0, 3]);
        expect(movedRowOrder(4, 3, -5)).toEqual([3, 0, 1, 2]);
        expect(movedRowOrder(4, 1, 1)).toEqual([0, 1, 2, 3]);
    });
    // Bug: C started on the row last clicked with the mouse after the arrow keys had moved the
    // selection (and the player) to another track
    it('starts the reorder mode on the selected track, not on a stale clicked row', () => {
        expect(reorderStartRow(rows, 0, '/m/b.mp3')).toBe(1);
        expect(reorderStartRow(rows, 2, '/m/a.mp3')).toBe(2);
        expect(reorderStartRow(rows, 1, '/elsewhere/b.mp3')).toBe(1);
        expect(reorderStartRow(rows, -1, undefined)).toBe(0);
        expect(reorderStartRow(rows, 9, '/m/b.mp3')).toBe(1);
    });
});
