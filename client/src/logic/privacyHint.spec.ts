import { describe, expect, it } from 'vitest';
import { isMacPermissionError } from './privacyHint';

// A folder refused by mistake in the macOS prompt can only be granted again in System Settings:
// the error dialog must point there instead of a bare "permission denied"
describe('isMacPermissionError', () => {
    it('knows a refused access by its code or by the OS text', () => {
        expect(isMacPermissionError({ action: 'error', code: 'fs.permissionDenied', params: { path: '/Volumes/DJ' } }, 'macos')).toBe(true);
        expect(isMacPermissionError({ action: 'error', message: 'Operation not permitted (os error 1)' }, 'macos')).toBe(true);
        expect(isMacPermissionError('Permission denied (os error 13)', 'macos')).toBe(true);
    });

    it('leaves other errors and other systems alone', () => {
        expect(isMacPermissionError({ action: 'error', code: 'fs.noSpace' }, 'macos')).toBe(false);
        expect(isMacPermissionError('WebSocket closed!', 'macos')).toBe(false);
        expect(isMacPermissionError(null, 'macos')).toBe(false);
        expect(isMacPermissionError({ code: 'fs.permissionDenied' }, 'windows')).toBe(false);
        expect(isMacPermissionError('Permission denied', 'linux')).toBe(false);
        expect(isMacPermissionError('Permission denied', undefined)).toBe(false);
    });
});
