// macOS asks for access to a protected folder (Documents, Desktop, an external drive...) only
// once: after "Don't Allow" the app cannot ask again, and the user grants it in System Settings.
// The error dialog then says so and offers a button that opens that page.

/** The OS error text of a refused access, when the backend sent no code */
const PERMISSION_TEXT = /permission denied|operation not permitted|os error (1|13)\)/i;

/** Whether `error` (an `error` event with a code, or a raw message) is a refused access on macOS */
export function isMacPermissionError(error: unknown, os: string | undefined): boolean {
    if (os !== 'macos') return false;
    if (error && typeof error === 'object') {
        const e = error as { code?: unknown; message?: unknown; error?: unknown };
        if (e.code === 'fs.permissionDenied') return true;
        return PERMISSION_TEXT.test(String(e.message ?? e.error ?? ''));
    }
    return PERMISSION_TEXT.test(String(error ?? ''));
}
