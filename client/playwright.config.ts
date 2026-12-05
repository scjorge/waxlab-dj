// Smoke tests (task 6.6): the real backend, isolated from the user's files and settings.
//
// The backend runs with a temporary HOME and data dir; the audio files are generated with ffmpeg
// inside that HOME. Nothing outside it is ever opened or written. Needs the release binary
// (`cargo build --release -p waxlab-dj`, with the current client embedded) and ffmpeg.
import { defineConfig } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

// The config is evaluated again in each worker: the main process picks the dir, workers inherit it
if (!process.env.WL_E2E_DIR) {
    process.env.WL_E2E_DIR = mkdtempSync(join(tmpdir(), 'waxlab-e2e-'));
}
const root = process.env.WL_E2E_DIR;
const home = join(root, 'home');
const music = join(home, 'Music', 'in');
const data = join(root, 'data');
const port = Number(process.env.WL_E2E_PORT ?? 36990);
const exe = process.platform === 'win32' ? 'waxlab-dj.exe' : 'waxlab-dj';
const bin = process.env.WL_E2E_BIN ?? resolve(process.cwd(), '..', 'target', 'release', exe);

if (!existsSync(music)) {
    mkdirSync(music, { recursive: true });
    mkdirSync(data, { recursive: true });
    const ffmpeg = process.env.WL_FFMPEG ?? 'ffmpeg';
    const tone = (file: string, freq: number, codec: string[], meta: string[] = []) =>
        execFileSync(ffmpeg, ['-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=${freq}:duration=3`, ...codec, ...meta, join(music, file)], { stdio: 'pipe' });
    tone('tone_a.mp3', 440, ['-c:a', 'libmp3lame', '-b:a', '128k'], ['-metadata', 'title=Tone A', '-metadata', 'artist=Test Artist']);
    tone('tone_b.mp3', 550, ['-c:a', 'libmp3lame', '-b:a', '128k'], ['-metadata', 'title=Tone B', '-metadata', 'artist=Test Artist']);
    tone('tone_c.opus', 660, ['-c:a', 'libopus', '-b:a', '64k'], ['-metadata', 'title=Tone C', '-metadata', 'artist=Test Artist']);
    // One folder per tool, so each run touches exactly one file
    for (const dir of ['conv', 'loud', 'ren']) mkdirSync(join(home, 'Music', dir), { recursive: true });
    tone('../conv/tone_d.wav', 770, ['-c:a', 'pcm_s16le']);
    tone('../loud/tone_e.mp3', 880, ['-c:a', 'libmp3lame', '-b:a', '128k']);
    tone('../ren/tone_f.mp3', 990, ['-c:a', 'libmp3lame', '-b:a', '128k'], ['-metadata', 'title=Renamed Title', '-metadata', 'artist=Renamed Artist']);
    // One file per format for the playback test (6.8). Vorbis: libvorbis is missing from some
    // ffmpeg builds (A8), the native encoder needs stereo
    const formats = join(home, 'Music', 'formats');
    mkdirSync(formats, { recursive: true });
    const fmt = (file: string, codec: string[], meta: string[] = []) =>
        tone(`../formats/${file}`, 500, codec, ['-metadata', `title=Format ${file}`, ...meta]);
    fmt('f.mp3', ['-c:a', 'libmp3lame', '-b:a', '128k']);
    fmt('f.flac', ['-c:a', 'flac']);
    fmt('f.wav', ['-c:a', 'pcm_s16le']);
    fmt('f.aiff', ['-c:a', 'pcm_s16be'], ['-write_id3v2', '1']);
    fmt('f.m4a', ['-c:a', 'aac', '-b:a', '128k']);
    try { fmt('f.ogg', ['-c:a', 'libvorbis']); } catch { fmt('f.ogg', ['-ac', '2', '-c:a', 'vorbis', '-strict', '-2']); }
    fmt('f.opus', ['-c:a', 'libopus', '-b:a', '64k']);
}

export default defineConfig({
    testDir: './e2e',
    timeout: 60_000,
    expect: { timeout: 15_000 },
    // One backend, one set of files: the tests run in order
    workers: 1,
    fullyParallel: false,
    retries: process.env.CI ? 1 : 0,
    reporter: process.env.CI ? [['list'], ['html', { open: 'never' }]] : 'list',
    use: {
        baseURL: `http://127.0.0.1:${port}`,
        viewport: { width: 1400, height: 900 },
        trace: 'retain-on-failure',
        screenshot: 'only-on-failure',
    },
    webServer: {
        command: `"${bin}" --server`,
        url: `http://127.0.0.1:${port}`,
        reuseExistingServer: false,
        timeout: 60_000,
        env: {
            HOME: home,
            USERPROFILE: home,
            XDG_MUSIC_DIR: join(home, 'Music'),
            WAXLAB_DATA_DIR: data,
            ONETAGGER_PORT: String(port),
            BROWSER: process.platform === 'win32' ? 'echo' : 'true',
            WL_E2E_DIR: root,
        },
    },
});
