// Library standardize (spec docs/specs/library-standardize.md): a profile of chained tools runs on a
// library folder in the background, followed phase by phase in Background tasks.
import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { addLibraryRoot, fileHasText, music, openApp, removeLibraryRoots } from './helpers';

test('a standardize run chains Repair, Converter and Loudness on a library folder', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    const lib = join(music, 'std-lib');
    const dir = join(lib, 'house');
    mkdirSync(dir, { recursive: true });
    for (const [i, freq] of [300, 400, 500].entries()) {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', [
            '-v', 'error', '-y', '-f', 'lavfi', '-i', `sine=frequency=${freq}:duration=3`, '-c:a', 'pcm_s16le', join(dir, `std_${i}.wav`),
        ], { stdio: 'pipe' });
    }
    await addLibraryRoot(page, lib);

    // A profile: Repair (on by default), the Converter and Loudness with their Default profiles
    await page.locator('[data-test=std-open]').click();
    const dialog = page.locator('[data-test=std-dialog]');
    await expect(dialog).toBeVisible();
    await page.waitForTimeout(400); // the dialog's open transition
    await dialog.locator('[data-test=std-new]').click();
    await expect(dialog.locator('[data-test=std-profile-select]')).toBeVisible();
    for (const tool of ['converter', 'loudness']) {
        const toggle = dialog.locator(`[data-test=std-toggle-${tool}]`);
        await toggle.click();
        await expect(toggle).toHaveAttribute('aria-checked', 'true');
    }
    await expect(dialog.locator('[data-test=std-issues]')).toHaveCount(0);

    // One folder of the library: outside it, Start stays off
    await dialog.locator('[data-test=std-scope]').getByRole('button', { name: 'One folder' }).click();
    const folder = dialog.locator('.tool-exp-wrap input').first();
    await folder.fill(music);
    await expect(dialog).toContainText('Choose a folder inside the library');
    await expect(dialog.locator('[data-test=std-start]')).toBeDisabled();
    await folder.fill(dir);
    for (const tool of ['converter', 'loudness']) {
        await expect(dialog.locator(`[data-test=std-toggle-${tool}]`)).toHaveAttribute('aria-checked', 'true');
    }
    await dialog.locator('[data-test=std-start]').click();
    const confirm = page.locator('.q-dialog').last();
    await expect(confirm).toContainText('Converter writes new files');
    await expect(confirm).toContainText('Loudness writes gain tags');
    await confirm.locator('[data-test=std-confirm-start]').click();

    // Background tasks: one card for the run, its phases inside it
    await page.locator('[data-test=tool-jobs-button]').click();
    const panel = page.locator('[data-test=tool-jobs-panel]');
    const card = panel.locator('[data-test=tool-job-card]').first();
    await expect(card).toContainText('Standardize');
    await expect(card).toContainText('Completed', { timeout: 90_000 });
    await expect(card).toContainText('Phase 3 of 3');
    await card.click();
    const phases = panel.locator('[data-test=std-phases]');
    for (const kind of ['repair', 'converter', 'loudness']) {
        await expect(phases.locator(`[data-test=std-phase-${kind}]`)).toContainText('Completed');
    }
    // The listing is the run's own log
    await expect(panel.locator('[data-test=tool-job-row]')).toHaveCount(3);

    // A phase opens its own log; back returns to the run
    await phases.locator('[data-test=std-phase-converter]').click();
    await expect(panel).toContainText('Standardize · Converter');
    await expect(panel.locator('[data-test=tool-job-row]')).toHaveCount(3);
    await panel.locator('[data-test=tool-jobs-back]').click();
    await expect(panel.locator('[data-test=std-phases]')).toBeVisible();

    // On disk: each file converted next to its original, and Loudness tagged the converted file
    for (const i of [0, 1, 2]) {
        expect(existsSync(join(dir, `std_${i}.wav`))).toBe(true);
        const mp3 = readFileSync(join(dir, `std_${i}.mp3`));
        expect(fileHasText(mp3, 'REPLAYGAIN_TRACK_GAIN') || fileHasText(mp3, 'replaygain_track_gain')).toBe(true);
    }

    await openApp(page, '/library');
    await removeLibraryRoots(page);
    expect(errors).toEqual([]);
});
