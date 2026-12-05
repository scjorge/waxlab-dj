// Screens split in 6.3: the parts moved into child components still work against the backend.
import { expect, test } from '@playwright/test';
import { openApp } from './helpers';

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
