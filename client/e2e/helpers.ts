import { expect, type Page } from '@playwright/test';
import { join } from 'node:path';

/// The isolated tree the backend runs in (see playwright.config.ts)
export const root = process.env.WL_E2E_DIR as string;
export const home = join(root, 'home');
export const music = join(home, 'Music');
export const inbox = join(music, 'in');

/// Open the app and wait until the backend answered `init`
export async function openApp(page: Page, route = '/') {
    await page.goto('/#' + route);
    await expect(page.getByRole('tab', { name: 'Explorer' })).toBeVisible();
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

/// Open a tool (Converter, Loudness, Renamer...) on its Run tab with `dir` as the input
export async function toolRun(page: Page, route: string, dir: string) {
    await openApp(page, route);
    await page.getByRole('tab', { name: 'Run' }).click();
    const input = page.locator('.tool-exp-wrap input').first();
    await input.fill(dir);
    await expect(input).toHaveValue(dir);
}

/// The file contains `text`, in any encoding ID3/Vorbis use (Latin-1/UTF-8 or UTF-16)
export function fileHasText(bytes: Buffer, text: string) {
    return bytes.includes(Buffer.from(text, 'utf8')) || bytes.includes(Buffer.from(text, 'utf16le'));
}
