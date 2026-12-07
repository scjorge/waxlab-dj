// Edit export options (spec docs/specs/edit-export-options.md): a mixdown to 24-bit FLAC, loudness
// normalized, master + one file per track, with the options kept for the next time.
import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { explorerAt, inbox, music, nav } from './helpers';

const edits = join(music, 'waxlab', 'edits');

/** Codec line ffmpeg prints for a file: `Audio: flac, 48000 Hz, stereo, s32 (24 bit)` */
function audioLine(path: string): string {
    let text = '';
    try {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', ['-hide_banner', '-i', path], { stdio: 'pipe' });
    } catch (e) {
        // Without an output ffmpeg exits with an error after printing the stream info
        text = String((e as { stderr?: Buffer }).stderr ?? '');
    }
    return text.split('\n').find(l => l.includes('Audio:')) ?? '';
}

test('Edit: a mixdown exports with the chosen options, master and tracks, and the options are kept', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await explorerAt(page, inbox);
    await nav(page, 'Edit').click();
    await page.getByLabel('Project Name').fill('E2E Export');
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.locator('.edit-project-title')).toContainText('E2E Export');

    // One clip on the active track
    await page.locator('.edit-mode-btn').nth(1).click();
    await page.locator('.edit-side-item', { hasText: 'tone_a.mp3' }).dblclick();
    await expect(page.locator('.edit-clip-row')).toHaveCSS('visibility', 'visible', { timeout: 20_000 });

    // The dialog: 24-bit FLAC, loudness -14 LUFS, master + tracks
    const tool = (icon: string) => page.locator('.edit-toolbar .q-btn', { has: page.locator(`.${icon}`) }).first();
    await tool('mdi-export').click();
    // The export dialog by its title (Windows may show another, empty, dialog layer after a reload)
    const dialog = page.locator('.q-dialog', { has: page.locator('.wl-dialog__title', { hasText: 'Export Mixdown' }) });
    await expect(dialog.getByLabel('File Name')).toHaveValue('E2E Export');
    await dialog.locator('[data-test=export-format]').click();
    await page.getByRole('option', { name: 'FLAC', exact: true }).click();
    await dialog.getByLabel('Bit depth').click();
    await page.getByRole('option', { name: '24-bit' }).click();
    await dialog.locator('[data-test=export-normalize]').getByRole('button', { name: 'Loudness' }).click();
    await dialog.locator('[data-test=export-targets]').getByRole('button', { name: 'Master + tracks' }).click();
    await expect(dialog).toContainText('FLAC · 24-bit · Source rate · Stereo · -14 LUFS');
    await dialog.getByRole('button', { name: 'Export Mixdown' }).click();
    await expect(page.getByText('Mixdown exported')).toBeVisible({ timeout: 30_000 });
    await expect(dialog).toHaveCount(0);

    // The master and the track file, in 24-bit FLAC
    const master = join(edits, 'E2E Export.flac');
    expect(existsSync(master)).toBe(true);
    expect(audioLine(master)).toContain('flac');
    expect(audioLine(master)).toContain('24 bit');
    const trackFiles = readdirSync(join(edits, 'E2E Export'));
    expect(trackFiles).toHaveLength(1);
    expect(trackFiles[0]).toMatch(/\.flac$/);

    // A second export never replaces the first
    await tool('mdi-export').click();
    await dialog.locator('[data-test=export-targets]').getByRole('button', { name: 'Master', exact: true }).click();
    await dialog.getByRole('button', { name: 'Export Mixdown' }).click();
    await expect(dialog).toHaveCount(0, { timeout: 30_000 });
    expect(existsSync(join(edits, 'E2E Export (copy).flac'))).toBe(true);

    // The options come back after a reload (they are in the settings)
    await page.reload();
    const card = page.locator('.edit-hub-card', { hasText: 'E2E Export' });
    await card.click();
    await expect(page.locator('.edit-project-title')).toContainText('E2E Export', { timeout: 20_000 });
    await tool('mdi-export').click();
    await expect(dialog).toContainText('FLAC · 24-bit · Source rate · Stereo · -14 LUFS');
    await dialog.getByRole('button', { name: 'Cancel' }).click();

    // Leave the hub and the music folder as they were (the visual baseline has no projects)
    rmSync(join(music, 'waxlab'), { recursive: true, force: true });
    await page.getByRole('button', { name: 'Projects' }).click();
    await card.locator('.q-btn', { has: page.locator('.mdi-delete-outline') }).click();
    await page.locator('.q-dialog').getByRole('button', { name: 'Delete Project' }).click();
    await expect(card).toHaveCount(0);

    expect(errors).toEqual([]);
});
