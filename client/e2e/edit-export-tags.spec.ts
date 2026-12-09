// Bug: every Edit project exported with the tags (and the file name) of the first one exported.
// Each project now keeps its own export name and tags, edited in a dialog of their own.
import { expect, test, type Page } from '@playwright/test';
import { execFileSync } from 'node:child_process';
import { rmSync } from 'node:fs';
import { join } from 'node:path';
import { explorerAt, inbox, music, nav } from './helpers';

const edits = join(music, 'waxlab', 'edits');

/** The title and artist ffmpeg prints for a file (its "Metadata:" lines) */
function tagsOf(path: string): { title?: string; artist?: string } {
    let text = '';
    try {
        execFileSync(process.env.WL_FFMPEG ?? 'ffmpeg', ['-hide_banner', '-i', path], { stdio: 'pipe' });
    } catch (e) {
        // Without an output ffmpeg exits with an error after printing the stream info
        text = String((e as { stderr?: Buffer }).stderr ?? '');
    }
    const tag = (name: string) => new RegExp(`^\\s*${name}\\s*: (.*)$`, 'im').exec(text)?.[1]?.trim();
    return { title: tag('title'), artist: tag('artist') };
}

const tool = (page: Page, icon: string) => page.locator('.edit-toolbar .q-btn', { has: page.locator(`.${icon}`) }).first();
const tagsDialog = (page: Page) => page.locator('.q-dialog', { has: page.locator('.wl-dialog__title', { hasText: 'Export tags' }) });
const exportDialog = (page: Page) => page.locator('.q-dialog', { has: page.locator('.wl-dialog__title', { hasText: 'Export Mixdown' }) });

async function newProject(page: Page, name: string) {
    await page.getByLabel('Project Name').fill(name);
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.locator('.edit-project-title')).toContainText(name);
    await page.locator('.edit-mode-btn').nth(1).click();
    await page.locator('.edit-side-item', { hasText: 'tone_a.mp3' }).dblclick();
    await expect(page.locator('.edit-clip-row')).toHaveCSS('visibility', 'visible', { timeout: 20_000 });
}

/** Give the project's export this artist in the tags dialog, then export it as WAV */
async function exportWithArtist(page: Page, artist: string) {
    await tool(page, 'mdi-export').click();
    const dialog = exportDialog(page);
    await dialog.locator('[data-test=export-tags]').click();
    const tags = tagsDialog(page);
    await tags.getByLabel('Artist').fill(artist);
    await tags.getByRole('button', { name: 'Save' }).click();
    await expect(tags).toHaveCount(0);
    await expect(dialog.locator('[data-test=export-tags-summary]')).toContainText(artist);
    await dialog.getByRole('button', { name: 'Export Mixdown' }).click();
    await expect(dialog).toHaveCount(0, { timeout: 30_000 });
}

async function deleteProject(page: Page, name: string) {
    const card = page.locator('.edit-hub-card', { hasText: name });
    await card.locator('.q-btn', { has: page.locator('.mdi-delete-outline') }).click();
    await page.locator('.q-dialog').getByRole('button', { name: 'Delete Project' }).click();
    await expect(card).toHaveCount(0);
}

test('Edit: each project exports with its own name and tags, edited in their own dialog', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await explorerAt(page, inbox);
    await nav(page, 'Edit').click();

    await newProject(page, 'Tags A');
    await exportWithArtist(page, 'DJ A');
    expect(tagsOf(join(edits, 'Tags A.wav'))).toEqual({ title: 'Tags A', artist: 'DJ A' });

    // A second project starts from its own name, with none of the first one's tags
    await page.getByRole('button', { name: 'Projects' }).click();
    await newProject(page, 'Tags B');
    await tool(page, 'mdi-export').click();
    const dialog = exportDialog(page);
    await expect(dialog.getByLabel('File Name')).toHaveValue('Tags B');
    await expect(dialog.locator('[data-test=export-tags-summary]')).not.toContainText('DJ A');
    // Cancel in the tags dialog leaves the tags as they were
    await dialog.locator('[data-test=export-tags]').click();
    const tags = tagsDialog(page);
    await expect(tags.getByLabel('Title')).toHaveValue('Tags B');
    await tags.getByLabel('Artist').fill('Not saved');
    await tags.getByRole('button', { name: 'Cancel' }).click();
    await expect(dialog.locator('[data-test=export-tags-summary]')).not.toContainText('Not saved');
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await exportWithArtist(page, 'DJ B');
    expect(tagsOf(join(edits, 'Tags B.wav'))).toEqual({ title: 'Tags B', artist: 'DJ B' });

    // Back in the first project, its own tags again
    await page.getByRole('button', { name: 'Projects' }).click();
    await page.locator('.edit-hub-card', { hasText: 'Tags A' }).click();
    await expect(page.locator('.edit-project-title')).toContainText('Tags A', { timeout: 20_000 });
    await tool(page, 'mdi-export').click();
    await expect(dialog.locator('[data-test=export-tags-summary]')).toContainText('DJ A');
    await expect(dialog.getByLabel('File Name')).toHaveValue('Tags A');
    if (process.env.WL_SCREENSHOTS) {
        await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'export-dialog.png') });
        await dialog.locator('[data-test=export-tags]').click();
        await page.waitForTimeout(400);
        await page.screenshot({ path: join(process.env.WL_SCREENSHOTS, 'export-tags-dialog.png') });
        await page.keyboard.press('Escape');
    }
    await dialog.getByRole('button', { name: 'Cancel' }).click();

    // Leave the hub and the music folder as they were (the visual baseline has no projects)
    rmSync(join(music, 'waxlab'), { recursive: true, force: true });
    await page.getByRole('button', { name: 'Projects' }).click();
    await deleteProject(page, 'Tags A');
    await deleteProject(page, 'Tags B');

    expect(errors).toEqual([]);
});
