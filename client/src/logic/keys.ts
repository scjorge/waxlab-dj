// Keys that mean the same in every list of the app

/** The physical key, the character it typed and the legacy key code of a keyboard event */
type KeyLike = { code?: string, key?: string, keyCode?: number };

/** J: the next row. Also by the character (other layouts), by ∆ (Alt+J on a Mac) and by the
 *  legacy key code (webviews that leave `code` empty) */
export function isJKey(e: KeyLike): boolean {
    return e.code === 'KeyJ' || e.key === 'j' || e.key === 'J' || e.key === '∆' || e.keyCode === 74;
}

/** K: the previous row, the same ways as J (˚ is Alt+K on a Mac) */
export function isKKey(e: KeyLike): boolean {
    return e.code === 'KeyK' || e.key === 'k' || e.key === 'K' || e.key === '˚' || e.keyCode === 75;
}
