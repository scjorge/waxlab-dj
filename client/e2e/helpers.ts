import { expect, type Locator, type Page } from '@playwright/test';
import { join } from 'node:path';
import { closeDialog, openDialog } from './dialogs';

/// The isolated tree the backend runs in (see playwright.config.ts)
export const root = process.env.WL_E2E_DIR as string;
export const home = join(root, 'home');
export const music = join(home, 'Music');
export const inbox = join(music, 'in');

/// A screen's item in the app sidebar (ADR 004), by its label
export function nav(page: Page, label: string) {
    return page.locator('[data-test=app-sidebar]').getByRole('link', { name: label, exact: true });
}

/// Wait out the short "Loading platforms..." dialog the app may show after it opens (it covers
/// the page, so drags under it go nowhere)
export async function noStartupDialog(page: Page) {
    await page.getByText('Loading platforms...').waitFor({ timeout: 3000 }).catch(() => undefined);
    await expect(page.locator('.q-dialog')).toHaveCount(0);
}

/// Open the app and wait until the backend answered `init`
export async function openApp(page: Page, route = '/') {
    await page.goto('/#' + route);
    await expect(nav(page, 'Explorer')).toBeVisible();
}

/// Show `dir` in the Explorer's first pane, typed into its address bar (never the default folder:
/// on Windows that is the real user's Music)
export async function explorerAt(page: Page, dir: string) {
    await openApp(page, '/explorer');
    const pane = page.locator('.exp-breadcrumbs').first();
    await pane.dblclick();
    const input = page.locator('.exp-path-input input').first();
    await input.fill(dir);
    await input.press('Enter');
    await expect(page.locator('.exp-crumb.text-primary').first()).toHaveText(dir.split(/[\\/]/).filter(Boolean).pop() as string);
}

/// An Explorer row by its file name
export function row(page: Page, name: string) {
    return page.locator('.exp-row', { has: page.getByText(name, { exact: true }) }).first();
}

/// Choose `dir` in a folder field: its click opens the explorer in a dialog, the path is typed in
/// its address bar and confirmed
export async function pickFolder(page: Page, field: Locator, dir: string) {
    await field.click();
    const picker = page.locator('.q-dialog', { has: page.locator('[data-test=folder-picker-confirm]') });
    const input = picker.locator('.tool-exp-wrap input').first();
    await expect(input).toBeVisible();
    await input.fill(dir);
    await picker.locator('[data-test=folder-picker-confirm]').click();
    await expect(picker).toHaveCount(0);
    await expect(field).toContainText(dir.split(/[\\/]/).filter(Boolean).pop() as string);
}

/// Open a tool (Converter, Loudness, Renamer...) on its Run tab with `dir` as the input
export async function toolRun(page: Page, route: string, dir: string) {
    await openApp(page, route);
    await page.getByRole('tab', { name: 'Run' }).click();
    await pickFolder(page, page.locator('[data-test=folder-path-field]').first(), dir);
}

/// Earlier tests that open a folder in the Tag view leave it as a Library root; the baseline is the
/// empty Library, whatever ran before
export async function removeLibraryRoots(page: Page) {
    const remove = page.locator('[data-test=lib-root-remove]');
    // The roots load after the page: wait for a root or the empty-Library hint
    await expect(remove.or(page.getByText('Add one or more folders to define your Library')).first()).toBeVisible();
    while (await remove.count() > 0) {
        const n = await remove.count();
        await remove.first().click();
        await expect(remove).toHaveCount(n - 1);
    }
}

/// The file contains `text`, in any encoding ID3/Vorbis use (Latin-1/UTF-8 or UTF-16)
export function fileHasText(bytes: Buffer, text: string) {
    return bytes.includes(Buffer.from(text, 'utf8')) || bytes.includes(Buffer.from(text, 'utf16le'));
}

/// Screenshot of one dialog's card to `path` (for before/after shots in notes and reviews): opens it
/// with its recipe of e2e/dialogs.ts, then undoes what the recipe left behind
export async function shotDialog(page: Page, id: string, path: string) {
    try {
        const card = await openDialog(page, id);
        await card.screenshot({ path, animations: 'disabled' });
    } finally {
        await closeDialog(page, id);
    }
}

/** Add `dir` as a Library root with the Library's folder dialog */
export async function addLibraryRoot(page: Page, dir: string) {
    await openApp(page, '/library');
    await removeLibraryRoots(page);
    await page.getByRole('button', { name: 'Add Folder' }).first().click();
    const dialog = page.locator('.q-dialog', { has: page.locator('.wl-dialog__title', { hasText: 'Add Folder' }) });
    const input = dialog.locator('.tool-exp-wrap input').first();
    // The dialog clears its field once its open transition ends
    await expect(input).toBeVisible();
    await page.waitForTimeout(400);
    await input.fill(dir);
    await expect(input).toHaveValue(dir);
    await dialog.getByRole('button', { name: 'Confirm' }).click();
    await expect(page.locator('[data-test=lib-root]').first()).toBeVisible();
}
