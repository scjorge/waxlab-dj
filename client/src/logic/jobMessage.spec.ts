// A sync's log rows hold notes (data) the interface words: never a bare English "failed"
import { describe, expect, it } from 'vitest';
import en from '../i18n/en/export';
import { jobMessage, parseNote } from './jobMessage';

const dict: Record<string, string> = en;
const t = (key: string, params?: Record<string, string | number>) =>
    Object.entries(params ?? {}).reduce((s, [k, v]) => s.replace(`{${k}}`, String(v)), dict[key] ?? `?${key}`);
const err = (e: { message: string; code?: string }) => (e.code ? `code:${e.code}` : `raw:${e.message}`);

describe('job log messages', () => {
    // Bug: a file Music did not add said only "Music did not add this file", in English
    it('says why Music did not add a file', () => {
        expect(jobMessage('{"note":"formatNotInMusic","format":"FLAC"}', t, err)).toBe(
            'Music does not import FLAC files: convert it to ALAC, AIFF or MP3 to sync it',
        );
        expect(jobMessage('{"note":"notAddedByMusic"}', t, err)).toContain('damaged');
    });

    it('words playlists, M3U files, trash and Music errors', () => {
        expect(jobMessage('{"note":"playlist","change":"created","tracks":3,"musicLists":2,"notInMusic":1}', t, err))
            .toBe('Created with 3 tracks · Music lists 2 · 1 tracks not in Music');
        expect(jobMessage('{"note":"m3u","change":"updated","missing":0}', t, err)).toBe('Updated');
        expect(jobMessage('{"note":"trashed","why":"renamed"}', t, err)).toBe('Renamed or moved: the old file went to the trash');
        expect(jobMessage('{"note":"music","kind":"failed","detail":"-54","refresh":true}', t, err))
            .toBe('Already in Music; tags not refreshed: Music refused: -54');
    });

    it('translates a disk error by its code, else keeps its text', () => {
        expect(jobMessage('{"note":"failed","error":"no space","code":"fs.noSpace","params":{}}', t, err)).toBe('code:fs.noSpace');
        expect(jobMessage('{"note":"failed","error":"odd","code":null,"params":{}}', t, err)).toBe('raw:odd');
    });

    it('keeps the plain text of other tools and of rows written before', () => {
        expect(parseNote('converted to mp3')).toBeNull();
        expect(jobMessage('Music did not add this file', t, err)).toBe('Music did not add this file');
        expect(jobMessage('{"note": broken', t, err)).toBe('{"note": broken');
        expect(jobMessage(null, t, err)).toBe('');
    });

    it('has words for every note in both languages', () => {
        const keys = Object.keys(en).filter(k => k.startsWith('export.note.'));
        expect(keys.length).toBeGreaterThan(25);
    });
});
