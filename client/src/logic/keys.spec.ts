import { describe, expect, it } from 'vitest';
import { isJKey, isKKey } from './keys';

describe('list keys', () => {
    it('J and K by key, character, Mac Alt character and legacy code', () => {
        for (const e of [{ code: 'KeyJ' }, { key: 'j' }, { key: 'J' }, { key: '∆' }, { keyCode: 74 }]) expect(isJKey(e), JSON.stringify(e)).toBe(true);
        for (const e of [{ code: 'KeyK' }, { key: 'k' }, { key: 'K' }, { key: '˚' }, { keyCode: 75 }]) expect(isKKey(e), JSON.stringify(e)).toBe(true);
        expect(isJKey({ code: 'KeyK', key: 'k', keyCode: 75 })).toBe(false);
        expect(isKKey({ code: 'KeyJ', key: 'j', keyCode: 74 })).toBe(false);
    });
});
