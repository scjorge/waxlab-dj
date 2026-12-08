// The Tag list knows where its tracks come from: the place's name, the folder's library button,
// rows dragged onto a playlist of the left panel, and a loaded playlist edited as on the Playlists
// screen (C reorder mode, row buttons, harmony and similarity); the tag layout button hides the
// inspector and the mood / genre bars.
import { expect, test } from '@playwright/test';
import { join } from 'node:path';
import { addLibraryRoot, explorerAt, inbox, openApp, removeLibraryRoots, row } from './helpers';

const shots = process.env.WL_SCREENSHOTS;

test('Tag: place name, library button, drag to a playlist, and a playlist edited in the list', async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(e.message));
    await page.setViewportSize({ width: 1500, height: 900 });

    // Two playlists: one filled from the Explorer, one filled by dragging rows in Tag
    await openApp(page, '/playlists');
    const tree = page.locator('.pl-tree-root').first();
    for (const name of ['Tag Set', 'Tag Drop']) {
        await tree.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-playlist-plus') }).click();
        const dialog = page.locator('.q-dialog').last();
        await dialog.locator('input').first().fill(name);
        await dialog.getByRole('button', { name: 'Save' }).click();
        await expect(tree.getByText(name, { exact: true })).toBeVisible();
    }
    await explorerAt(page, inbox);
    await row(page, 'tone_a.mp3').click();
    await row(page, 'tone_b.mp3').click({ modifiers: ['ControlOrMeta'] });
    await row(page, 'tone_c.opus').click({ modifiers: ['ControlOrMeta'] });
    await row(page, 'tone_b.mp3').click({ button: 'right' });
    await page.locator('.q-menu').getByText('Add to Playlist', { exact: true }).click();
    await page.locator('.q-menu').getByText('Tag Set', { exact: true }).click();

    // A library folder opened in Tag: its name, and the library button lit
    await addLibraryRoot(page, inbox);
    await page.locator('[data-test=lib-root-tag]').first().click();
    await expect(page).toHaveURL(/#\/tag/);
    const place = page.locator('[data-test=qt-place]');
    await expect(place).toContainText('in');
    const libBtn = page.locator('[data-test=qt-library-toggle]');
    await expect(libBtn).toHaveAttribute('aria-pressed', 'true');
    const table = page.locator('[data-test=qt-track-table]');
    await expect(table.locator('.qt-row')).toHaveCount(3, { timeout: 10_000 });
    if (shots) {
        await page.waitForTimeout(500); // the route's transition
        await page.screenshot({ path: join(shots, 'tag-folder.png') });
    }

    // The left panel opens on Playlists; a row dragged onto "Tag Drop" is added to it
    const panel = page.locator('.qfb-root');
    await expect(panel.locator('.wl-segmented .q-btn').first()).toContainText('Playlists');
    await panel.getByText('Playlists', { exact: true }).click();
    const target = panel.locator('[data-pl-node-id]', { hasText: 'Tag Drop' });
    const src = (await table.locator('.qt-row').first().boundingBox())!;
    const dst = (await target.boundingBox())!;
    await page.mouse.move(src.x + 10, src.y + 5);
    await page.mouse.down();
    await page.mouse.move(src.x + 40, src.y + 20, { steps: 4 });
    await page.mouse.move(dst.x + dst.width / 2, dst.y + dst.height / 2, { steps: 8 });
    await expect(target).toHaveClass(/drop-target-active/);
    await page.mouse.up();
    await expect(target).toContainText('1');

    // The playlist in Tag: its name, the row buttons, harmony and similarity
    await panel.getByText('Tag Set', { exact: true }).click();
    await expect(place).toContainText('Tag Set');
    const titles = () => table.locator('.qtt-names__title').allInnerTexts();
    await expect.poll(async () => (await titles()).length, { timeout: 10_000 }).toBe(3);
    await expect(page.getByRole('button', { name: 'Harmony' })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Similarity' })).toBeVisible();
    // The move buttons show once the list is in the playlist's own order (not sorted); other
    // tests of the shared backend may have retitled a file: the rows' own titles
    await expect(table.locator('.qt-row').first().getByRole('button', { name: 'Move up' })).toBeVisible();
    const [ta, tb, tc] = await titles();

    // C: the first row down one, Enter keeps it (saved in the playlist)
    await table.getByText(ta, { exact: true }).click();
    await page.keyboard.press('KeyC');
    await page.keyboard.press('ArrowDown');
    await expect.poll(titles).toEqual([tb, ta, tc]);
    await page.keyboard.press('Enter');
    if (shots) await page.screenshot({ path: join(shots, 'tag-playlist.png') });
    // Escape in a second round puts the order back
    await page.keyboard.press('KeyC');
    await page.keyboard.press('ArrowUp');
    await expect.poll(titles).toEqual([ta, tb, tc]);
    await page.keyboard.press('Escape');
    await expect.poll(titles).toEqual([tb, ta, tc]);
    // Bug: C started on the row clicked with the mouse after the arrow keys had moved on. Click
    // the first row, move to the second with the keyboard: C moves the second one
    await table.getByText(tb, { exact: true }).click();
    await page.keyboard.press('ArrowDown');
    await expect(table.locator('.qt-row').nth(1).locator('.qt-tile-thin-selected')).toBeVisible();
    await page.keyboard.press('KeyC');
    await page.keyboard.press('ArrowDown');
    await expect.poll(titles).toEqual([tb, tc, ta]);
    await page.keyboard.press('Escape');
    await expect.poll(titles).toEqual([tb, ta, tc]);

    // Row buttons: up on the last row, then remove it
    await table.locator('.qt-row').nth(2).getByRole('button', { name: 'Move up' }).click();
    await expect.poll(titles).toEqual([tb, tc, ta]);
    await table.locator('.qt-row').nth(2).locator('[data-test=qt-pl-remove]').click();
    await expect.poll(titles).toEqual([tb, tc]);

    // The Playlists screen has the same order
    await openApp(page, '/playlists');
    await page.locator('.pl-tree-root').getByText('Tag Set', { exact: true }).click();
    await expect.poll(() => page.locator('[data-test=pl-row] .plt-names__title').allInnerTexts()).toEqual([tb, tc]);

    // The tag layout button hides the inspector and the bars, and brings them back
    await openApp(page, '/tag');
    await table.getByText(tb, { exact: true }).click();
    await expect(page.locator('.qt-inspector')).toBeVisible();
    await page.locator('[data-test=qt-tag-layout]').click();
    await expect(page.locator('.qt-inspector')).toHaveCount(0);
    if (shots) await page.screenshot({ path: join(shots, 'tag-layout-off.png') });
    await page.locator('[data-test=qt-tag-layout]').click();
    await expect(page.locator('.qt-inspector')).toBeVisible();
    // Unselected again: Tag reopens the track selected when it was left, in later tests too
    await table.getByText(tb, { exact: true }).click({ modifiers: ['ControlOrMeta'] });
    await expect(page.getByText('Select a track to see its details')).toBeVisible();

    await openApp(page, '/library');
    await removeLibraryRoots(page);
    expect(errors).toEqual([]);
});
