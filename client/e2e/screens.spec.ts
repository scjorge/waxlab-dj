// Screens split in 6.3: the parts moved into child components still work against the backend.
import { expect, test } from '@playwright/test';
import { copyFileSync, existsSync, mkdirSync, readdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { explorerAt, inbox, music, noStartupDialog, openApp, row, nav } from './helpers';

test('Playlists: create a playlist, rename it, and create a smart playlist', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await openApp(page, '/playlists');
    const tree = page.locator('.pl-tree-root').first();

    // New playlist dialog
    await tree.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-playlist-plus') }).click();
    const dialog = page.locator('.q-dialog').last();
    await dialog.locator('input').first().fill('E2E Warmup');
    await dialog.getByRole('button', { name: 'Save' }).click();
    await expect(tree.getByText('E2E Warmup', { exact: true })).toBeVisible();

    // Rename through the same dialog
    await tree.getByText('E2E Warmup', { exact: true }).click();
    await tree.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-pencil-outline') }).click();
    const edit = page.locator('.q-dialog').last();
    await expect(edit.locator('input').first()).toHaveValue('E2E Warmup');
    await edit.locator('input').first().fill('E2E Peak');
    await edit.getByRole('button', { name: 'Save' }).click();
    await expect(tree.getByText('E2E Peak', { exact: true })).toBeVisible();

    // Smart playlist: name prompt, then the rules dialog
    await tree.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-auto-fix') }).click();
    const prompt = page.locator('.q-dialog').last();
    await prompt.locator('input').first().fill('E2E Smart');
    await prompt.getByRole('button', { name: 'OK' }).click();
    const rules = page.locator('.q-dialog').last();
    await expect(rules.getByText('E2E Smart')).toBeVisible();
    await rules.getByRole('button', { name: 'Save' }).click();
    await expect(tree.getByText('E2E Smart', { exact: true })).toBeVisible();

    expect(errors).toEqual([]);
});

test('Settings: every tab opens with its content', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await openApp(page);
    await page.locator('[data-test=open-settings]').click();
    const dialog = page.locator('.q-dialog').last();
    for (const tab of ['Studio', 'Explorer', 'Stream', 'Edit', 'General']) {
        await dialog.getByRole('tab', { name: tab, exact: true }).click();
    }
    // General: the language picker and the updates section are there
    await expect(dialog.getByText('yt-dlp').first()).toBeVisible();
    // Explorer: the transfer options
    await dialog.getByRole('tab', { name: 'Explorer', exact: true }).click();
    await expect(dialog.getByText('File conflict behavior')).toBeVisible();
    // Stream: the file name preview follows the template
    await dialog.getByRole('tab', { name: 'Stream', exact: true }).click();
    await expect(dialog.getByText('Daft Punk - One More Time').first()).toBeVisible();
    expect(errors).toEqual([]);
});

test('Explorer: context menu duplicates, a row drag moves into a folder, a new tab shows Places', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const dir = join(music, 'split-explorer');
    const dest = join(dir, 'dest');
    // A retry starts from the same folder as the first attempt
    rmSync(dir, { recursive: true, force: true });
    mkdirSync(dest, { recursive: true });
    copyFileSync(join(inbox, 'tone_b.mp3'), join(dir, 'tone_b.mp3'));
    await explorerAt(page, dir);

    // Context menu (ExplorerContextMenu) -> Duplicate
    await row(page, 'tone_b.mp3').click({ button: 'right' });
    await page.locator('.q-menu').getByText('Duplicate', { exact: true }).click();
    await expect.poll(() => readdirSync(dir).filter((f) => f.endsWith('.mp3')).length).toBe(2);
    expect(existsSync(join(dir, 'tone_b.mp3'))).toBe(true);
    // The list shows the copy before rows are measured: a re-render mid-drag moved the copy
    // instead (CI, Windows and Linux)
    await expect(page.locator('.exp-row')).toHaveCount(3);

    // Row drag (useRowDrag) onto the "dest" folder moves the file
    await page.keyboard.press('Escape');
    const src = await row(page, 'tone_b.mp3').boundingBox();
    const target = await row(page, 'dest').boundingBox();
    await page.mouse.move(src!.x + 40, src!.y + src!.height / 2);
    await page.mouse.down();
    await page.mouse.move(src!.x + 60, src!.y + src!.height / 2 + 10, { steps: 4 });
    await page.mouse.move(target!.x + 40, target!.y + target!.height / 2, { steps: 8 });
    await page.mouse.up();
    await expect.poll(() => existsSync(join(dest, 'tone_b.mp3'))).toBe(true);
    expect(existsSync(join(dir, 'tone_b.mp3'))).toBe(false);

    // Keyboard shortcut (usePaneKeys) opens a new tab on the Places page (ExplorerPlaces)
    await row(page, 'dest').click();
    await page.keyboard.press('ControlOrMeta+KeyT');
    await expect(page.getByText('Quick Access', { exact: true }).first()).toBeVisible();
    expect(errors).toEqual([]);
});

test('Help: the dialog shows the screen\'s own help page and pages through it', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const expected: Record<string, string> = {
        '/explorer': 'Explorer', '/tag': 'Studio', '/playlists': 'Playlist', '/edit': 'Edit',
    };
    for (const [route, word] of Object.entries(expected)) {
        await openApp(page, route);
        await page.locator('.help-button-container .q-btn').click();
        const card = page.locator('.help-card');
        await expect(card).toBeVisible();
        await expect(card.locator('.text-subtitle2.text-primary').first()).toContainText(word, { ignoreCase: true });
        await expect(card.getByText('1 / ', { exact: false })).toBeVisible();
        await card.locator('.help-page-icon-forward').click();
        await expect(card.getByText('2 / ', { exact: false })).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(card).toBeHidden();
    }
    expect(errors).toEqual([]);
});

test('Discovery: each mode shows its panel and results area', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await openApp(page, '/discovery');
    const sidebar = page.locator('.discovery-sidebar');
    // The mode toggle sits in the toolbar, the mode's options in the side panel
    const mode = (label: string) => page.locator('[data-test=disc-mode]').getByRole('button', { name: label });

    await mode('Seed & Grow').click();
    await expect(sidebar.getByText('Seed Tracks', { exact: true })).toBeVisible();
    // Presets and Camelot filter live in the seeds panel and write the shared state
    await sidebar.getByRole('button', { name: 'Similarity' }).click();
    await expect(sidebar.locator('.monospace', { hasText: '70%' }).first()).toBeVisible();
    // The Camelot filter is under "More filters", closed until opened
    await sidebar.getByText('More filters', { exact: true }).click();
    await sidebar.locator('.camelot-pill', { hasText: '8A' }).click();
    await expect(sidebar.locator('.camelot-pill-active', { hasText: '8A' })).toBeVisible();
    await sidebar.locator('input').first().fill('tone');
    await expect(sidebar.getByRole('button', { name: 'Discover Tracks' })).toBeVisible();

    await mode('Set Journey').click();
    await expect(sidebar.getByRole('button', { name: 'Build Journey' })).toBeDisabled();

    await mode('2D Galaxy').click();
    await expect(page.locator('canvas.galaxy-canvas')).toBeVisible();
    await expect(sidebar.getByRole('button', { name: 'Refresh Galaxy' })).toBeVisible();

    await mode('Clusters').click();
    await expect(sidebar.getByRole('button', { name: 'Discover Clusters' })).toBeVisible();

    // Back to seeds: the state chosen before is still there
    await mode('Seed & Grow').click();
    await expect(sidebar.locator('.camelot-pill-active', { hasText: '8A' })).toBeVisible();
    expect(errors).toEqual([]);
});

test('Playlists: tracks added from the Explorer; row menu, duplicate, remove and reorder mode', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    // "E2E Peak" was created by the first Playlists test; add two files to it from the Explorer menu
    await explorerAt(page, inbox);
    await row(page, 'tone_a.mp3').click();
    await row(page, 'tone_b.mp3').click({ modifiers: ['ControlOrMeta'] });
    await row(page, 'tone_b.mp3').click({ button: 'right' });
    await page.locator('.q-menu').getByText('Add to Playlist', { exact: true }).click();
    await page.locator('.q-menu').getByText('E2E Peak', { exact: true }).click();

    // The Playlists screen is out of the sidebar: its route still opens it
    await openApp(page, '/playlists');
    await page.locator('.pl-tree-root').getByText('E2E Peak', { exact: true }).click();
    const rows = page.locator('[data-test=pl-row]');
    await expect(rows).toHaveCount(2);
    await expect(page.locator('.playlists-toolbar')).toContainText('2');

    // Row menu (PlaylistTrackMenu)
    await rows.first().click({ button: 'right' });
    await expect(page.locator('.q-menu').getByText('Show Similar', { exact: true })).toBeVisible();
    await page.keyboard.press('Escape');

    // D duplicates the selected row, R removes it again (usePlaylistKeys)
    await rows.first().click();
    await page.keyboard.press('KeyD');
    await expect(rows).toHaveCount(3);
    await rows.nth(2).click();
    await page.keyboard.press('KeyR');
    await expect(rows).toHaveCount(2);

    // C enters the reorder mode (PlaylistSelectionBars banner), Esc leaves it
    await rows.first().click();
    await page.keyboard.press('KeyC');
    await expect(page.locator('.pl-reorder-bar')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(page.locator('.pl-reorder-bar')).toBeHidden();

    // Sorting by a column (PlaylistTableHeader)
    await page.locator('[data-test=pl-head-titleArtist]').getByText('Title / Artist').click();
    await expect(page.locator('[data-test=pl-head-titleArtist] .mdi-arrow-up')).toBeVisible();

    // The header's menu adds a column (Album) and the rows get its cell
    const albumHead = page.locator('[data-test=pl-head-album]');
    await expect(albumHead).toHaveCount(0);
    await page.locator('[data-test=pl-head-titleArtist]').click({ button: 'right' });
    await page.locator('[data-test=pl-columns-menu]').getByText('Album', { exact: true }).click();
    await expect(albumHead).toBeVisible();
    await page.keyboard.press('Escape');

    // Dragging a header cell onto another moves the column there
    const head = async (id: string) => (await page.locator(`[data-test=pl-head-${id}]`).boundingBox())!;
    const from = await head('album');
    const to = await head('titleArtist');
    await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
    await page.mouse.down();
    await page.mouse.move(to.x + 20, to.y + to.height / 2, { steps: 6 });
    await page.mouse.up();
    await expect.poll(async () => (await head('album')).x).toBeLessThan((await head('titleArtist')).x);

    // Back to the defaults
    await page.locator('[data-test=pl-head-titleArtist]').click({ button: 'right' });
    await page.locator('[data-test=pl-columns-menu]').getByText('Reset columns').click();
    await expect(albumHead).toHaveCount(0);
    expect(errors).toEqual([]);
});

test('Playlists: on a narrow window the track table scrolls sideways to the last column', async ({ page }) => {
    // Regression: the table block grew to the sum of the column widths inside the clipped main
    // panel, so its scroll box never got narrower than its content and the right-hand columns
    // were cut off with no horizontal scroll
    await openApp(page, '/playlists');
    await page.locator('.pl-tree-root').getByText('E2E Peak', { exact: true }).click();
    await expect(page.locator('[data-test=pl-row]').first()).toBeVisible();
    await page.setViewportSize({ width: 900, height: 700 });

    const table = page.locator('.playlists-table .wl-track-table__body');
    await expect.poll(() => table.evaluate((el) => {
        const main = el.closest('.playlists-main') as HTMLElement;
        return el.getBoundingClientRect().right <= main.getBoundingClientRect().right + 1;
    })).toBe(true);
    const box = await table.evaluate((el) => ({ client: el.clientWidth, scroll: el.scrollWidth }));
    expect(box.scroll).toBeGreaterThan(box.client);

    // The last header cell can be scrolled into the visible part of the panel
    await table.evaluate((el) => { el.scrollLeft = el.scrollWidth; });
    const lastTh = table.locator('[data-test=pl-head] [data-col-id]').last();
    const visible = await lastTh.evaluate((th) => {
        const main = th.closest('.playlists-main') as HTMLElement;
        return th.getBoundingClientRect().right <= main.getBoundingClientRect().right + 1;
    });
    expect(visible).toBe(true);
});

test('Player deck: play, hot cue set and clear, loop, key shift, tap tempo, waveform colour', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    // A double-click in the Explorer plays the file (no Library folder is added: later screenshots
    // expect an empty Library)
    await explorerAt(page, inbox);
    await row(page, 'tone_a.mp3').dblclick();
    await expect(page.locator('.dj-time-remaining')).not.toHaveText('-00:00.0');
    const elapsed = page.locator('.dj-time-elapsed');
    await expect.poll(async () => (await elapsed.textContent())?.trim(), { timeout: 15_000 }).not.toBe('00:00.0');
    // Pause, then play / pause again from the deck
    const play = page.getByTestId('player-play');
    await play.click();
    await expect(play.locator('.mdi-play')).toBeVisible();
    await play.click();
    await expect(play.locator('.mdi-pause')).toBeVisible();
    await play.click();

    // Hot cue 1: click sets it (kept in the deck metadata), right-click clears it
    const pad = page.locator('.dj-pad').first();
    await pad.click();
    await expect(pad).toHaveClass(/dj-pad-set/);
    const meta = () => page.evaluate(() => {
        const map = JSON.parse(localStorage.getItem('waxlab_dj_deck_meta_v1') || '{}');
        const path = Object.keys(map).find((p) => p.endsWith('tone_a.mp3'));
        return path ? map[path] : null;
    });
    expect(typeof (await meta())?.hotCues?.[0]).toBe('number');
    await pad.click({ button: 'right' });
    await expect(pad).not.toHaveClass(/dj-pad-set/);
    expect((await meta())?.hotCues?.[0]).toBeNull();

    // Auto loop toggles on and off
    const loopBtn = page.locator('.dj-pill-group .q-btn', { hasText: /^4$/ });
    await loopBtn.click();
    await expect(loopBtn).toHaveClass(/bg-primary/);
    await loopBtn.click();
    await expect(loopBtn).not.toHaveClass(/bg-primary/);

    // Key shift +1 semitone, then reset
    const keyGroup = page.locator('.dj-pill-group', { hasText: 'st' });
    await keyGroup.locator('.q-btn', { has: page.locator('.mdi-plus') }).click();
    await expect(keyGroup).toContainText('+1st');
    await keyGroup.locator('.q-btn', { has: page.locator('.mdi-restore') }).click();
    await expect(keyGroup).toContainText('0st');

    // Tap tempo: four taps half a second apart land near 120 BPM
    const tap = page.getByRole('button', { name: 'TAP' });
    for (let i = 0; i < 4; i++) {
        await tap.click();
        if (i < 3) await page.waitForTimeout(500);
    }
    const bpmText = page.locator('.dj-pill-group', { hasText: 'BPM' }).locator('.text-weight-bold').first();
    await expect.poll(async () => Number((await bpmText.textContent())?.trim())).toBeGreaterThan(90);
    expect(Number((await bpmText.textContent())?.trim())).toBeLessThan(130);

    // Waveform colour menu stores the choice
    await page.locator('.q-btn', { has: page.locator('.mdi-palette') }).click();
    await page.getByText('Mono White', { exact: true }).click();
    expect(await page.evaluate(() => localStorage.getItem('waxlab_dj_wave_theme_v1'))).toBe('mono');

    expect(errors).toEqual([]);
});

test('Tag: grouped filter, spectrogram, and each batch tool dialog opens for the selection', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await explorerAt(page, inbox);
    await page.getByRole('button', { name: 'Open in Studio' }).click();
    await nav(page, 'Studio').click();
    await expect(page.getByText('Tone A', { exact: true }).first()).toBeVisible();
    const filtered = page.locator('span', { hasText: 'Filtered:' }).locator('.monospace');
    const before = Number(await filtered.textContent());
    expect(before).toBeGreaterThan(1);

    // Grouped filter: a new group (title contains) with "Tone A" leaves one track; the default group's
    // empty genre rule filters nothing; clearing brings them all back
    await page.locator('.q-btn', { has: page.locator('.mdi-filter-variant') }).click();
    await page.getByRole('button', { name: 'Add group' }).click();
    await page.locator('.qt-filter-builder input[placeholder="Value..."]').last().fill('Tone A');
    await expect(filtered).toHaveText('1');
    await page.locator('.qt-filter-builder').getByRole('button', { name: 'Clear' }).click();
    await expect(filtered).toHaveText(String(before));
    await page.locator('.q-btn', { has: page.locator('.mdi-filter-variant') }).click();
    await expect(page.locator('.qt-filter-builder')).toHaveCount(0);

    // Spectrogram of the selected track (shared dialog)
    await page.getByText('Tone A', { exact: true }).first().click();
    await page.locator('.qt-batch-bar .q-btn', { has: page.locator('.mdi-waveform') }).click();
    const spec = page.locator('.q-dialog').last();
    await expect(spec.getByText('Audio Spectrogram')).toBeVisible();
    await expect(spec.locator('img')).toBeVisible({ timeout: 20_000 });
    await spec.getByRole('button', { name: 'Close' }).click();
    await expect(page.locator('.q-dialog')).toHaveCount(0);

    // Each batch tool opens its dialog for the one selected track; closed without running
    const tools: [string, string][] = [
        ['Auto Rename', 'tone_a.mp3'],
        ['Loudness', 'tone_a.mp3'],
        ['Converter', 'Convert Audio Format'],
        ['Analyzer', 'tone_a.mp3'],
        ['Repair', 'tone_a.mp3'],
    ];
    for (const [tool, text] of tools) {
        await page.locator('.qt-batch-bar .q-btn', { has: page.locator('.mdi-toolbox-outline') }).click();
        await page.locator('.q-menu .q-item', { hasText: tool }).first().click();
        const dialog = page.locator('.q-dialog').last();
        await expect(dialog.getByText(text).first()).toBeVisible();
        await dialog.getByRole('button', { name: /^(Cancel|Close)$/ }).first().click();
        await expect(page.locator('.q-dialog')).toHaveCount(0);
    }

    // Batch mode targets the whole filtered list: the converter becomes the batch converter
    await page.locator('.qt-batch-bar .q-checkbox').click();
    await page.locator('.qt-batch-bar .q-btn', { has: page.locator('.mdi-toolbox-outline') }).click();
    await page.locator('.q-menu .q-item', { hasText: 'Converter' }).first().click();
    const batch = page.locator('.q-dialog').last();
    await expect(batch).toContainText(String(before));
    await batch.getByRole('button', { name: /^(Cancel|Close)$/ }).first().click();
    await expect(page.locator('.q-dialog')).toHaveCount(0);
    await page.locator('.qt-batch-bar .q-checkbox').click();

    expect(errors).toEqual([]);
});

test('Edit: project with a clip from the side explorer; duplicate, undo / redo, play, delete, save and reopen', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    // The editor's side explorer shows the Explorer's first pane
    await explorerAt(page, inbox);
    await nav(page, 'Edit').click();

    // New project from the hub
    await page.getByLabel('Project Name').fill('E2E Edit');
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.locator('.edit-project-title')).toContainText('E2E Edit');

    // Tracks panel: add a track
    const headers = page.locator('.edit-track-header');
    const nTracks = await headers.count();
    await page.getByRole('button', { name: 'Add Track' }).click();
    await expect(headers).toHaveCount(nTracks + 1);

    // Side explorer: double-click a file adds it as a clip on the active track (selected, inspector shows)
    await page.locator('.edit-mode-btn').nth(1).click();
    await page.locator('.edit-side-item', { hasText: 'tone_a.mp3' }).dblclick();
    const inspector = page.locator('.edit-clip-row');
    await expect(inspector).toHaveCSS('visibility', 'visible', { timeout: 20_000 });
    const tool = (icon: string) => page.locator('.edit-toolbar .q-btn', { has: page.locator(`.${icon}`) }).first();
    await expect(tool('mdi-undo')).toBeEnabled();

    // Duplicate, undo, redo
    await tool('mdi-content-duplicate').click();
    await expect(tool('mdi-redo')).toBeDisabled();
    await tool('mdi-undo').click();
    await expect(tool('mdi-redo')).toBeEnabled();
    await tool('mdi-redo').click();
    await expect(tool('mdi-redo')).toBeDisabled();

    // Play moves the LCD clock; stop
    const lcd = page.locator('.edit-lcd-time').first();
    const t0 = await lcd.textContent();
    await tool('mdi-play').click();
    await expect.poll(async () => await lcd.textContent(), { timeout: 15_000 }).not.toBe(t0);
    await tool('mdi-stop').click();

    // Delete the selected clip, then undo brings it back
    await tool('mdi-delete-outline').click();
    await expect(inspector).toHaveCSS('visibility', 'hidden');
    await tool('mdi-undo').click();

    // Save, back to the hub, reopen: the clips are there
    await tool('mdi-content-save-outline').click();
    await page.getByRole('button', { name: 'Projects' }).click();
    const card = page.locator('.edit-hub-card', { hasText: 'E2E Edit' });
    await expect(card).toBeVisible();
    await card.click();
    await expect(page.locator('.edit-project-title')).toContainText('E2E Edit');
    await expect(tool('mdi-stop')).toBeEnabled();

    // Leave the hub as it was (the visual baseline has no projects)
    await page.getByRole('button', { name: 'Projects' }).click();
    await card.locator('.q-btn', { has: page.locator('.mdi-delete-outline') }).click();
    await page.locator('.q-dialog').getByRole('button', { name: 'Delete Project' }).click();
    await expect(card).toHaveCount(0);

    expect(errors).toEqual([]);
});

test('Tag side panels: hide, show and drag to resize, kept after a reload (6.7)', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await page.setViewportSize({ width: 1400, height: 900 });
    await openApp(page, '/tag');
    const drawer = page.locator('.q-drawer--left');
    const handle = page.locator('.panel-resizer-left');
    const width = async () => Math.round((await drawer.boundingBox())!.width);
    await expect(handle).toBeVisible();
    const start = await width();
    expect(start).toBeGreaterThan(100);

    // Hide leaves a strip with the button, show brings the same width back
    await handle.locator('.panel-resizer-btn').click();
    await expect(handle).toHaveClass(/panel-resizer-hidden/);
    await expect.poll(width).toBe(14);
    await handle.locator('.panel-resizer-btn').click();
    await expect(handle).not.toHaveClass(/panel-resizer-hidden/);
    await expect.poll(width).toBe(start);

    // Drag the edge 60 px to the right (clear of the button in the middle)
    const box = (await handle.boundingBox())!;
    const y = box.y + 40;
    await page.mouse.move(box.x + box.width / 2, y);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2 + 30, y, { steps: 3 });
    await page.mouse.move(box.x + box.width / 2 + 60, y, { steps: 3 });
    await page.mouse.up();
    await expect.poll(width).toBe(start + 60);

    // Saved with the settings (the save leaves through the websocket: give it a moment before the
    // reload drops the connection)
    await page.waitForTimeout(1000);
    await page.reload();
    await expect(page.locator('.panel-resizer-left')).toBeVisible();
    // The start-up "Loading platforms..." dialog covers the page until it closes
    await expect(page.locator('.q-dialog')).toHaveCount(0);
    await expect.poll(width).toBe(start + 60);

    // Back to how it was, for the other tests
    const box2 = (await page.locator('.panel-resizer-left').boundingBox())!;
    await page.mouse.move(box2.x + box2.width / 2, box2.y + 40);
    await page.mouse.down();
    await page.mouse.move(box2.x + box2.width / 2 - 60, box2.y + 40, { steps: 5 });
    await page.mouse.up();
    await expect.poll(width).toBe(start);
    expect(errors).toEqual([]);
});

test('r042_on_the_tag_view_with_tracks_a_dialog_gets_its_keys', async ({ page }) => {
    // Tracks loaded in the Tag view turn its shortcuts on
    await explorerAt(page, join(music, 'formats'));
    await page.getByRole('button', { name: 'Open in Studio' }).click();
    await nav(page, 'Studio').click();
    await page.getByText('Format f.flac', { exact: true }).first().click();
    const remaining = page.locator('.dj-time-remaining');
    await expect(remaining).not.toHaveText('-00:00.0');
    const loaded = await remaining.textContent();

    // Escape closes the help dialog
    await page.locator('.help-button-container .q-btn').click();
    const card = page.locator('.help-card');
    await expect(card).toBeVisible();
    // Arrow keys and Space belong to the dialog, not to the track list and player behind it
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('Space');
    await page.keyboard.press('Escape');
    await expect(card).toBeHidden();
    await expect(remaining).toHaveText(loaded!);
    await expect(page.getByTestId('player-play').locator('.mdi-play')).toBeVisible();
});

// Settings > Edit and > Stream: the default folder shows as a path; a click opens the explorer in
// a dialog to change it (the explorer is no longer embedded in the settings)
test('a default folder in Settings opens the explorer to change it', async ({ page }) => {
    const dir = join(music, 'edits-default');
    mkdirSync(dir, { recursive: true });
    await openApp(page);
    await noStartupDialog(page);
    await page.locator('[data-test=open-settings]').click();
    await page.getByRole('tab', { name: 'Edit' }).click();
    const settings = page.locator('.q-dialog').first();
    await expect(settings.locator('.tool-exp-wrap')).toHaveCount(0);
    await settings.locator('[data-test=folder-path-field]').click();
    const picker = page.locator('.q-dialog', { has: page.locator('.tool-exp-wrap') });
    const input = picker.locator('.tool-exp-wrap input').first();
    await expect(input).toBeVisible();
    await input.fill(dir);
    await picker.locator('[data-test=folder-picker-confirm]').click();
    await expect(picker).toHaveCount(0);
    await expect(settings.locator('[data-test=folder-path-field]')).toContainText('edits-default');
    // Back to the default, which the Edit export test expects
    await settings.getByRole('button', { name: 'Reset to default' }).click();
    await expect(settings.locator('[data-test=folder-path-field]')).not.toContainText('edits-default');
});
