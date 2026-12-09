// Join clips (spec docs/specs/edit-join-clips.md): two clips of a track joined into one rendered
// file in the project's audio folder, then undone back to the two clips.
import { expect, test } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { explorerAt, inbox, music, nav, root } from './helpers';

/** Seconds and codec of a file, as ffmpeg prints them */
function audioInfo(path: string): { seconds: number; codec: string } {
    let text = '';
    try {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', ['-hide_banner', '-i', path], { stdio: 'pipe' });
    } catch (e) {
        // Without an output ffmpeg exits with an error after printing the stream info
        text = String((e as { stderr?: Buffer }).stderr ?? '');
    }
    const [, h, m, s] = /Duration: (\d+):(\d+):([\d.]+)/.exec(text) ?? [];
    return {
        seconds: Number(h) * 3600 + Number(m) * 60 + Number(s),
        codec: /Audio: (\w+)/.exec(text)?.[1] ?? '',
    };
}

/** The joined files of every project of the isolated data folder */
function joinedFiles(): string[] {
    const projects = join(root, 'data', 'edit_projects');
    if (!existsSync(projects)) return [];
    return readdirSync(projects, { withFileTypes: true })
        .filter(e => e.isDirectory() && existsSync(join(projects, e.name, 'audio')))
        .flatMap(e => readdirSync(join(projects, e.name, 'audio')).map(f => join(projects, e.name, 'audio', f)))
        .filter(f => f.includes('(joined)'));
}

test('Edit: two clips of a track join into one rendered clip, and undo brings them back', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await explorerAt(page, inbox);
    await nav(page, 'Edit').click();
    await page.getByLabel('Project Name').fill('E2E Join');
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.locator('.edit-project-title')).toContainText('E2E Join');
    await page.locator('.edit-mode-btn').nth(1).click();
    await page.locator('.edit-side-item', { hasText: 'tone_a.mp3' }).dblclick();
    const inspector = page.locator('.edit-clip-row');
    await expect(inspector).toHaveCSS('visibility', 'visible', { timeout: 20_000 });
    const joinBtn = page.locator('[data-test=edit-join]');
    // One clip: nothing to join
    await expect(joinBtn).toBeDisabled();

    // A copy right after it, then both selected
    await page.keyboard.press('ControlOrMeta+d');
    await page.keyboard.press('ControlOrMeta+a');
    await expect(inspector).toHaveCSS('visibility', 'hidden');
    await expect(joinBtn).toBeEnabled();
    if (process.env.WL_SCREENSHOTS) {
        await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'join-before.png') });
    }

    await page.keyboard.press('ControlOrMeta+j');
    await expect(page.getByText('Clips joined')).toBeVisible({ timeout: 30_000 });
    // One clip now, selected
    await expect(inspector).toHaveCSS('visibility', 'visible');
    if (process.env.WL_SCREENSHOTS) {
        await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'join-after.png') });
    }
    await page.keyboard.press('ControlOrMeta+a');
    await expect(joinBtn).toBeDisabled();

    // The joined file: lossless, as long as the two clips together, in the project's audio folder
    const files = joinedFiles();
    expect(files.map(f => f.split(/[\\/]/).pop())).toEqual(['tone_a (joined).wav']);
    const source = audioInfo(join(inbox, 'tone_a.mp3'));
    const joined = audioInfo(files[0]);
    expect(joined.codec).toBe('pcm_f32le');
    expect(Math.abs(joined.seconds - 2 * source.seconds)).toBeLessThan(0.2);

    // One undo: the two clips again
    await page.keyboard.press('ControlOrMeta+z');
    await page.keyboard.press('ControlOrMeta+a');
    await expect(joinBtn).toBeEnabled();

    // Leave the hub and the music folder as they were (the visual baseline has no projects)
    await page.keyboard.press('Escape');
    rmSync(join(music, 'waxlab'), { recursive: true, force: true });
    await page.getByRole('button', { name: 'Projects' }).click();
    const card = page.locator('.edit-hub-card', { hasText: 'E2E Join' });
    await card.locator('.q-btn', { has: page.locator('.mdi-delete-outline') }).click();
    await page.locator('.q-dialog').getByRole('button', { name: 'Delete Project' }).click();
    await expect(card).toHaveCount(0);

    expect(errors).toEqual([]);
});
