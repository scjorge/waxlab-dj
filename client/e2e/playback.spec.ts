// Playback of every format through both routes (task 6.8, A7): natively in the webview (<audio>
// streamed from /audio_file) and decoded by the backend (WAV from /audio), and the fallback from
// the first to the second when the webview fails or stalls. The CI runs this in Chromium on the
// three systems (the engine of WebView2 on Windows); WebKit (macOS, Linux) is in the manual
// checklist of phase 7.
import { expect, test, type Page } from '@playwright/test';
import { join } from 'node:path';
import { explorerAt, music } from './helpers';

const formatsDir = join(music, 'formats');
const FORMATS = ['f.mp3', 'f.flac', 'f.wav', 'f.aiff', 'f.m4a', 'f.ogg', 'f.opus'];

type Route = 'native' | 'decoded';

/// Show the formats folder in the Tag view
async function openFormats(page: Page) {
    await explorerAt(page, formatsDir);
    await page.getByRole('button', { name: 'Open in Library' }).click();
    await page.getByRole('tab', { name: 'Tag' }).click();
    await expect(page.getByText('Format f.mp3', { exact: true }).first()).toBeVisible();
}

/// Play one file and wait for the clock to move; the routes it loaded through, in order
async function play(page: Page, file: string): Promise<Route[]> {
    const routes: Route[] = [];
    const onRequest = (r: { url(): string }) => {
        const url = new URL(r.url());
        if (url.searchParams.get('path')?.endsWith(file) !== true) return;
        if (url.pathname === '/audio_file') routes.push('native');
        if (url.pathname === '/audio') routes.push('decoded');
    };
    page.on('request', onRequest);
    await page.getByText(`Format ${file}`, { exact: true }).first().click();
    await expect(page.locator('.dj-time-remaining')).not.toHaveText('-00:00.0');
    await page.getByTestId('player-play').click();
    const elapsed = page.locator('.dj-time-elapsed');
    await expect.poll(async () => (await elapsed.textContent())?.trim(), { timeout: 20_000 }).not.toBe('00:00.0');
    await page.getByTestId('player-play').click();
    page.off('request', onRequest);
    return [...new Set(routes)];
}

/// Open Settings › General; the "Always stream tracks" checkbox
async function streamBox(page: Page) {
    await page.locator('.q-btn', { has: page.locator('.mdi-cog') }).first().click();
    const dialog = page.locator('.q-dialog').last();
    await dialog.getByRole('tab', { name: 'General', exact: true }).click();
    return dialog.getByRole('checkbox', { name: /Always stream tracks/ });
}

/// Closing the dialog saves the settings
async function closeSettings(page: Page) {
    await page.mouse.click(30, 450);
    await expect(page.locator('.q-dialog')).toHaveCount(0);
}

/// Settings › General › "Always stream tracks"
async function setAlwaysStream(page: Page, on: boolean) {
    const box = await streamBox(page);
    if ((await box.getAttribute('aria-checked')) !== String(on)) await box.click();
    await expect(box).toHaveAttribute('aria-checked', String(on));
    await closeSettings(page);
}

/// Turn "always stream" off and wait until the backend has it: the save goes through the websocket,
/// and a page closed right after the dialog loses it (on Windows the next spec then started with
/// every deck streaming)
async function resetAlwaysStream(page: Page) {
    await page.unrouteAll({ behavior: 'ignoreErrors' });
    await setAlwaysStream(page, false);
    await expect(async () => {
        await page.reload();
        // The startup dialog ("Loading platforms...") closes first
        await expect(page.locator('.q-dialog')).toHaveCount(0, { timeout: 10_000 });
        const box = await streamBox(page);
        const saved = await box.getAttribute('aria-checked');
        if (saved !== 'false') await box.click();
        await closeSettings(page);
        expect(saved).toBe('false');
    }).toPass({ timeout: 30_000 });
}

test.describe.configure({ mode: 'serial' });

test('every format plays decoded by the backend (the default for short tracks)', async ({ page }) => {
    await openFormats(page);
    for (const file of FORMATS) {
        expect(await play(page, file), file).toEqual(['decoded']);
    }
});

test('with "always stream", every format plays: natively when the webview can, decoded when not', async ({ page }, info) => {
    await openFormats(page);
    await setAlwaysStream(page, true);
    try {
        const used: Record<string, Route[]> = {};
        for (const file of FORMATS) {
            used[file] = await play(page, file);
            // native, decoded, or native then decoded: never nothing
            expect(used[file].length, file).toBeGreaterThan(0);
        }
        // The webview the test runs in says which formats it plays natively
        info.annotations.push({ type: 'routes', description: JSON.stringify(used) });
        // Every Chromium plays these natively
        for (const file of ['f.mp3', 'f.flac', 'f.wav', 'f.ogg', 'f.opus']) expect(used[file], file).toEqual(['native']);
        // No webview engine the app runs on plays AIFF natively: the backend decodes it
        expect(used['f.aiff']).toEqual(['decoded']);
    } finally {
        await resetAlwaysStream(page);
    }
});

test('a webview that claims a format and then fails on it falls back to the backend', async ({ page }) => {
    // Every format "probably" plays: AIFF then fails in the <audio> element
    await page.addInitScript(() => {
        HTMLMediaElement.prototype.canPlayType = () => 'probably';
    });
    await openFormats(page);
    await setAlwaysStream(page, true);
    try {
        expect(await play(page, 'f.aiff')).toEqual(['native', 'decoded']);
    } finally {
        await resetAlwaysStream(page);
    }
});

test('a native load that stalls without an error falls back to the backend', async ({ page }) => {
    // The streamed file never answers (a webview that hangs on the format)
    await page.route('**/audio_file?**', () => { /* never fulfilled */ });
    await openFormats(page);
    await setAlwaysStream(page, true);
    try {
        expect(await play(page, 'f.mp3')).toEqual(['native', 'decoded']);
    } finally {
        await resetAlwaysStream(page);
    }
});

test('a native load that fails late, after play was pressed, falls back to the backend', async ({ page }) => {
    // The streamed file answers late with bytes no webview can play: the <audio> fails after
    // play was already pressed
    await page.route('**/audio_file?**', async (route) => {
        await new Promise((r) => setTimeout(r, 1500));
        await route.fulfill({ status: 200, contentType: 'audio/mpeg', body: 'not audio at all' });
    });
    await openFormats(page);
    await setAlwaysStream(page, true);
    try {
        expect(await play(page, 'f.flac')).toEqual(['native', 'decoded']);
    } finally {
        await resetAlwaysStream(page);
    }
});
