import { describe, expect, it, vi } from 'vitest';

let language = 'en';
vi.mock('./onetagger', () => ({ get1t: () => ({ settings: { value: { language } } }) }));

const { backendError } = await import('./i18n');

describe('backendError (phase 5.2)', () => {
    it('translates a known code with its parameters', () => {
        language = 'en';
        const e = { action: 'error', message: 'File exists: /m/b.mp3', code: 'fs.alreadyExists', params: { path: '/m/b.mp3' } };
        expect(backendError(e)).toBe('There is already a file or folder with this name: /m/b.mp3');
        language = 'pt-BR';
        expect(backendError(e)).toBe('Já existe um arquivo ou pasta com este nome: /m/b.mp3');
    });

    it('leaves out a parameter the backend did not have', () => {
        language = 'en';
        expect(backendError({ message: 'Permission denied (os error 13)', code: 'fs.permissionDenied', params: {} }))
            .toBe('No permission to change');
    });

    it('reads a file outcome and falls back to the text for an unknown code', () => {
        language = 'en';
        expect(backendError({ error: 'FFmpeg failed', code: 'media.ffmpeg', params: { detail: 'boom' } })).toBe('FFmpeg failed: boom');
        expect(backendError({ message: 'something new', code: 'nope.unknown' })).toBe('something new');
        expect(backendError({ message: 'something new' })).toBe('something new');
    });
});
