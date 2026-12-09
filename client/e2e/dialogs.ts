// Every dialog of the app, reachable from a test (ADR 001). One recipe per dialog component, plus
// the extra dialogs a file holds when they are cheap to reach. A recipe starts from a fresh page, reaches the dialog the way a user
// would and returns its card; `close` puts the app back the way the visual baselines expect it
// (empty Library, no playlists, no Edit projects).
import { expect, type Locator, type Page } from '@playwright/test';
import { rmSync } from 'node:fs';
import { join } from 'node:path';
import { addLibraryRoot, explorerAt, inbox, music, openApp, removeLibraryRoots, nav } from './helpers';
import { fakeServer } from './ws';

export interface DialogRecipe {
    id: string;
    /** Source file under client/src, as in the inventory */
    file: string;
    /** Opens the dialog and returns its card */
    open: (page: Page) => Promise<Locator>;
    /** Undo what `open` left behind (state on disk, in the backend or in the page) */
    close?: (page: Page) => Promise<void>;
}

/** The outermost element of the topmost open dialog */
export function topCard(page: Page): Locator {
    return page.locator('.q-dialog').last().locator('.q-dialog__inner > *').first();
}

async function shown(page: Page): Promise<Locator> {
    const card = topCard(page);
    await expect(card).toBeVisible();
    // Let the open transition finish before anyone measures or screenshots it
    await page.waitForTimeout(400);
    return card;
}

/** The startup dialog ("Loading platforms", created 25 ms after `init`) has come and gone */
async function settled(page: Page) {
    await page.waitForTimeout(200);
    await expect(page.locator('.q-dialog')).toHaveCount(0);
}

/** Open the app at `route`, settled */
async function start(page: Page, route = '/') {
    await openApp(page, route);
    await settled(page);
}

/** The Tag view with the inbox loaded (adds the inbox as a Library root; `leaveTag` removes it) */
async function tagView(page: Page) {
    await explorerAt(page, inbox);
    await settled(page);
    await page.getByRole('button', { name: 'Open in Studio' }).click();
    await nav(page, 'Studio').click();
    await expect(tile(page, 'Tone A')).toBeVisible();
}

async function leaveTag(page: Page) {
    await page.keyboard.press('Escape');
    await openApp(page, '/library');
    await removeLibraryRoots(page);
}

function tile(page: Page, title: string) {
    return page.locator('.qt-tile-thin', { hasText: title }).first();
}

/** Right-click a track of the Tag view and pick `item` (inside the Tools submenu when `tool`) */
async function tagMenu(page: Page, item: string, tool = false) {
    await tile(page, 'Tone A').click({ button: 'right' });
    const menu = page.locator('.q-menu');
    if (tool) {
        await menu.getByText('Tools', { exact: true }).click();
        await menu.last().getByText(item, { exact: true }).click();
    } else {
        await menu.getByText(item, { exact: true }).click();
    }
    return shown(page);
}

/** A Quick Tag tool dialog, opened from the track context menu */
function qtTool(id: string, file: string, item: string): DialogRecipe {
    return {
        id, file: `components/quicktag/tools/${file}.vue`,
        open: async (page) => {
            await tagView(page);
            return tagMenu(page, item, true);
        },
        close: leaveTag,
    };
}

/** A project with one clip on the active track, as e2e/edit-export.spec.ts builds it */
async function editProject(page: Page, name: string) {
    await explorerAt(page, inbox);
    await settled(page);
    await nav(page, 'Edit').click();
    await page.getByLabel('Project Name').fill(name);
    await page.getByRole('button', { name: 'Create' }).click();
    await expect(page.locator('.edit-project-title')).toContainText(name);
    await page.locator('.edit-mode-btn').nth(1).click();
    await page.locator('.edit-side-item', { hasText: 'tone_a.mp3' }).dblclick();
    await expect(page.locator('.edit-clip-row')).toHaveCSS('visibility', 'visible', { timeout: 20_000 });
}

async function deleteEditProject(page: Page, name: string) {
    await page.keyboard.press('Escape');
    rmSync(join(music, 'waxlab'), { recursive: true, force: true });
    await page.getByRole('button', { name: 'Projects' }).click();
    const card = page.locator('.edit-hub-card', { hasText: name });
    await card.locator('.q-btn', { has: page.locator('.mdi-delete-outline') }).click();
    await page.locator('.q-dialog').getByRole('button', { name: 'Delete Project' }).click();
    await expect(card).toHaveCount(0);
}

/** The components/ui gallery (DevTools → UI gallery) with its dialog open at `size` */
function gallery(size: string): DialogRecipe {
    return {
        id: `ui-gallery-${size}`, file: 'views/UiGallery.vue',
        open: async (page) => {
            await start(page);
            await page.locator('body').click({ position: { x: 5, y: 5 } });
            await page.keyboard.press('F3');
            await page.locator('[data-test=ui-gallery]').click();
            await expect(page.locator('.q-dialog')).toHaveCount(0);
            await page.locator(`[data-test=gallery-${size}]`).click();
            return shown(page);
        },
    };
}

const LAYOUT_PROJECT = 'Layout Probe';
const LAYOUT_SMART = 'Layout Smart';

export const DIALOGS: DialogRecipe[] = [
    // Reference (Phase 3)
    {
        id: 'edit-export', file: 'components/edit/EditExportDialog.vue',
        open: async (page) => {
            await editProject(page, LAYOUT_PROJECT);
            await page.locator('.edit-toolbar .q-btn', { has: page.locator('.mdi-export') }).first().click();
            return shown(page);
        },
        close: (page) => deleteEditProject(page, LAYOUT_PROJECT),
    },
    {
        id: 'edit-export-tags', file: 'components/edit/EditExportTagsDialog.vue',
        open: async (page) => {
            await editProject(page, LAYOUT_PROJECT);
            await page.locator('.edit-toolbar .q-btn', { has: page.locator('.mdi-export') }).first().click();
            await shown(page);
            await page.locator('[data-test=export-tags]').click();
            await expect(page.locator('.q-dialog')).toHaveCount(2);
            return shown(page);
        },
        close: async (page) => {
            await page.keyboard.press('Escape');
            await deleteEditProject(page, LAYOUT_PROJECT);
        },
    },

    // The layout components themselves (Phase 2): narrowest, reference and widest sizes
    gallery('sm'),
    gallery('md'),
    gallery('2xl'),

    // Batch 5.1: Quick Tag tools
    qtTool('qt-analyzer', 'QtAnalyzerDialog', 'Analyzer'),
    qtTool('qt-autotag', 'QtAutoTagDialog', 'Auto Tag'),
    {
        id: 'qt-batch-convert', file: 'components/quicktag/tools/QtBatchConvertDialog.vue',
        open: async (page) => {
            await tagView(page);
            await tile(page, 'Tone A').click();
            await tile(page, 'Tone B').click({ modifiers: ['ControlOrMeta'] });
            return tagMenu(page, 'Converter', true);
        },
        close: leaveTag,
    },
    qtTool('qt-convert', 'QtConvertDialog', 'Converter'),
    qtTool('qt-loudness', 'QtLoudnessDialog', 'Loudness'),
    qtTool('qt-rename', 'QtRenameDialog', 'Auto Rename'),
    qtTool('qt-repair', 'QtRepairDialog', 'Repair'),

    // Batch 5.2: Playlists and Discovery
    {
        id: 'playlist-node', file: 'components/playlists/PlaylistNodeDialog.vue',
        open: async (page) => {
            await start(page, '/playlists');
            await page.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-playlist-plus') }).first().click();
            return shown(page);
        },
    },
    {
        id: 'smart-rules', file: 'components/playlists/SmartRulesDialog.vue',
        open: async (page) => {
            await start(page, '/playlists');
            await page.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-auto-fix') }).first().click();
            const prompt = page.locator('.q-dialog').last();
            await prompt.locator('input').first().fill(LAYOUT_SMART);
            await prompt.getByRole('button', { name: 'OK' }).click();
            await expect(page.locator('.q-dialog').last().getByText(LAYOUT_SMART)).toBeVisible();
            return shown(page);
        },
        close: async (page) => {
            await page.keyboard.press('Escape');
            await expect(page.locator('.q-dialog')).toHaveCount(0);
            const tree = page.locator('.pl-tree-root').first();
            const node = tree.getByText(LAYOUT_SMART, { exact: true });
            if (await node.count() === 0) return;
            await node.click();
            await tree.locator('.pl-tree-header .q-btn', { has: page.locator('.mdi-delete-outline') }).click();
            await page.locator('.q-dialog').last().getByRole('button').last().click();
            await expect(node).toHaveCount(0);
        },
    },
    {
        id: 'discovery-playlist-tree', file: 'components/DiscoveryPlaylistTreeDialog.vue',
        open: async (page) => {
            await start(page, '/discovery');
            await page.locator('.disc-mode-toggle').getByRole('button', { name: 'Seed & Grow' }).click();
            await page.getByText('Seed from Playlist', { exact: true }).click();
            return shown(page);
        },
    },
    {
        id: 'discovery-track-picker', file: 'components/DiscoveryTrackPickerDialog.vue',
        open: async (page) => {
            await start(page, '/discovery');
            await page.locator('.disc-mode-toggle').getByRole('button', { name: 'Seed & Grow' }).click();
            await page.getByRole('button', { name: 'Pick Tracks...' }).click();
            return shown(page);
        },
    },
    {
        id: 'similar-tracks', file: 'components/SimilarTracksDialog.vue',
        open: async (page) => {
            await tagView(page);
            return tagMenu(page, 'Show Similar');
        },
        close: leaveTag,
    },

    // Batch 5.3: Settings and editors
    {
        id: 'settings', file: 'components/Settings.vue',
        open: async (page) => {
            await start(page);
            await page.locator('[data-test=open-settings]').click();
            return shown(page);
        },
    },
    {
        id: 'tag-editor', file: 'components/TagEditorDialog.vue',
        open: async (page) => {
            await tagView(page);
            return tagMenu(page, 'Edit Tags');
        },
        close: leaveTag,
    },
    {
        id: 'platforms-repo', file: 'components/PlatformsRepo.vue',
        // Nothing in the UI sends `repoManifest` today: the dialog only opens on that backend event,
        // so the recipe plays the event with a one-platform manifest
        open: async (page) => {
            const server = await fakeServer(page);
            await page.route('https://raw.githubusercontent.com/**', (route) => route.abort());
            await start(page, '/autotagger');
            server.push({
                action: 'repoManifest',
                manifest: [{
                    id: 'layout-probe', name: 'Layout Probe Platform', author: 'WaxLab tests',
                    description: 'A platform with a long description, to see how the card wraps it.',
                    version: '1.0.0', versions: { '1.0.0': '1' }, maxThreads: 1, requiresAuth: false,
                    language: 'rust',
                }],
            });
            // The fake platform targets no real app version: list it anyway
            await topCard(page).getByText('Show incompatible').click();
            await expect(topCard(page).getByText('Layout Probe Platform')).toBeVisible();
            return shown(page);
        },
    },
    {
        id: 'stream-connect', file: 'components/StreamPlatform.vue',
        // Spotify's connection settings need a connected account: the recipe reports one
        open: async (page) => {
            await fakeServer(page, {
                fromServer: (msg) => {
                    if (msg.action !== 'streamStatus') return msg;
                    const platforms = (msg.platforms as Record<string, unknown>[]).map((p) =>
                        p.platform === 'spotify' ? { ...p, connected: true, user: 'Layout Probe' } : p);
                    return { ...msg, platforms };
                },
                // The library of the fake account is empty
                fromClient: (msg) => msg.action === 'streamLibrary'
                    ? { action: 'streamLibrary', platform: msg.platform, collections: [] }
                    : undefined,
            });
            await start(page, '/stream');
            await page.getByRole('tab', { name: /Spotify/ }).click();
            await page.locator('.stream-platform-spotify .q-btn', { has: page.locator('.mdi-cog-outline') }).first().click();
            await page.locator('.q-menu').getByText('Connection settings').click();
            return shown(page);
        },
    },

    // Batch 5.4: small dialogs
    {
        id: 'exit', file: 'components/ExitDialog.vue',
        // The OS asks to quit (window close) while the Tag view has unsaved changes. If the app
        // ever decided to quit anyway, the stub keeps the test backend alive
        open: async (page) => {
            await tagView(page);
            await page.evaluate(() => {
                (window as unknown as { ipc: unknown }).ipc = { postMessage: () => undefined };
            });
            await tile(page, 'Tone A').click();
            await page.getByRole('button', { name: 'Add custom note' }).click();
            await page.locator('.q-dialog input').fill('layout');
            await page.keyboard.press('Enter');
            await start(page, '/library');
            await page.evaluate(() => {
                (window as unknown as { onWebviewEvent: (e: unknown) => void }).onWebviewEvent({ action: 'exit' });
            });
            return shown(page);
        },
        close: async (page) => {
            await page.reload();
            await start(page, '/library');
            await removeLibraryRoots(page);
        },
    },
    {
        id: 'image-picker', file: 'components/ImagePickerDialog.vue',
        open: async (page) => {
            await tagView(page);
            await tagMenu(page, 'Edit Tags');
            await topCard(page).locator('div.text-uppercase', { hasText: /album art/i }).locator('.q-btn').click();
            await expect(page.locator('.q-dialog')).toHaveCount(2);
            await topCard(page).getByRole('button', { name: /Choose image/ }).click();
            await expect(page.locator('.q-dialog')).toHaveCount(3);
            return shown(page);
        },
        close: async (page) => {
            await page.reload();
            await leaveTag(page);
        },
    },
    {
        id: 'spectrogram', file: 'components/SpectrogramDialog.vue',
        open: async (page) => {
            await tagView(page);
            return tagMenu(page, 'View Spectrogram');
        },
        close: leaveTag,
    },
    {
        id: 'keybind', file: 'components/Keybind.vue',
        open: async (page) => {
            await start(page);
            await page.locator('[data-test=open-settings]').click();
            await topCard(page).locator('.q-btn', { has: page.locator('.mdi-keyboard-outline') }).first().click();
            await expect(page.locator('.q-dialog')).toHaveCount(2);
            return shown(page);
        },
    },
    {
        id: 'explorer-info', file: 'components/explorer/ExplorerInfoDialog.vue',
        open: async (page) => {
            await explorerAt(page, music);
            await settled(page);
            await page.locator('.exp-row', { hasText: /^\s*in\b/ }).first().click({ button: 'right' });
            await page.locator('[data-test=exp-info]').click();
            const card = await shown(page);
            await expect(card.locator('[data-test=info-size]')).not.toContainText('Calculating');
            return card;
        },
    },
    {
        id: 'help', file: 'components/HelpButton.vue',
        open: async (page) => {
            await start(page, '/explorer');
            await page.locator('.help-button-container .q-btn').click();
            return shown(page);
        },
    },
    {
        id: 'dev-tools', file: 'components/DevTools.vue',
        open: async (page) => {
            await start(page);
            await page.locator('body').click({ position: { x: 5, y: 5 } });
            await page.keyboard.press('F3');
            return shown(page);
        },
    },

    // Batch 5.5: dialogs inside views and App
    {
        id: 'app-min-size', file: 'App.vue',
        // Shown while the window is smaller than 1200×550
        open: async (page) => {
            await start(page);
            const vp = page.viewportSize() ?? { width: 1400, height: 900 };
            await page.setViewportSize({ width: 1100, height: vp.height });
            return shown(page);
        },
        close: async (page) => {
            await page.setViewportSize({ width: 1400, height: 900 });
        },
    },
    {
        id: 'app-update', file: 'App.vue',
        // The update notice comes from GitHub: the recipe answers with a newer release
        open: async (page) => {
            await page.route('https://api.github.com/**', (route) => route.fulfill({
                json: {
                    tag_name: 'v999.0.0', html_url: 'https://example.invalid/release', assets: [],
                    body: '- A long changelog line that should wrap inside the dialog instead of widening it\n- Second line',
                },
            }));
            await start(page);
            await page.locator('.q-notification').getByRole('button', { name: 'Show' }).click();
            return shown(page);
        },
    },
    {
        id: 'library-folder', file: 'views/Library.vue',
        open: async (page) => {
            await start(page, '/library');
            await page.getByRole('button', { name: 'Add Folder' }).first().click();
            return shown(page);
        },
    },
    {
        id: 'standardize', file: 'components/standardize/StandardizeDialog.vue',
        open: async (page) => {
            await addLibraryRoot(page, inbox);
            await settled(page);
            await page.locator('[data-test=std-open]').click();
            const card = await shown(page);
            // A profile with every step on shows every row of the editor
            if (await card.locator('[data-test=std-profile-select]').count() === 0) {
                await card.locator('[data-test=std-new]').click();
            }
            for (const tool of ['analyzer', 'renamer', 'converter', 'loudness']) {
                const toggle = card.locator(`[data-test=std-toggle-${tool}]`);
                if (await toggle.getAttribute('aria-checked') !== 'true') await toggle.click();
            }
            await card.locator('[data-test=std-scope]').getByRole('button', { name: 'One folder' }).click();
            return card;
        },
        close: async (page) => {
            await page.keyboard.press('Escape');
            await openApp(page, '/library');
            await removeLibraryRoots(page);
        },
    },
    {
        id: 'export-editor', file: 'components/export/ExportEditor.vue',
        open: async (page) => {
            await start(page, '/library/export');
            await page.locator('[data-test=export-add]').click();
            await page.locator('[data-test=export-add-m3u]').click();
            const card = await shown(page);
            // The playlist tree too (the tallest state)
            await card.locator('[data-test=export-library]').click();
            await card.locator('[data-test=export-playlists]').getByRole('button', { name: 'Choose' }).click();
            return card;
        },
        close: async (page) => {
            await page.keyboard.press('Escape');
            await expect(page.locator('.q-dialog')).toHaveCount(0);
        },
    },
    {
        id: 'backup-editor', file: 'components/export/ExportBackupOptions.vue',
        open: async (page) => {
            await start(page, '/library/export');
            await page.locator('[data-test=export-add]').click();
            await page.locator('[data-test=export-add-backup]').click();
            const card = await shown(page);
            // Two copies (the tallest state)
            await card.locator('[data-test=backup-add-copy]').click();
            return card;
        },
        close: async (page) => {
            await page.keyboard.press('Escape');
            await expect(page.locator('.q-dialog')).toHaveCount(0);
        },
    },
    {
        id: 'autotagger-cli', file: 'views/Autotagger.vue',
        open: async (page) => {
            await start(page, '/autotagger');
            await page.getByRole('tab', { name: 'Run' }).click();
            await page.locator('.q-btn', { has: page.locator('.mdi-console') }).first().click();
            return shown(page);
        },
    },
    {
        id: 'qt-note', file: 'views/QuickTag.vue',
        open: async (page) => {
            await tagView(page);
            await tile(page, 'Tone A').click();
            await page.getByRole('button', { name: 'Add custom note' }).click();
            return shown(page);
        },
        close: async (page) => {
            await page.reload();
            await leaveTag(page);
        },
    },
];

export function recipe(id: string): DialogRecipe {
    const r = DIALOGS.find((d) => d.id === id);
    if (!r) throw new Error(`No dialog recipe "${id}"`);
    return r;
}

/** Run the recipe of dialog `id` and return its card */
export async function openDialog(page: Page, id: string): Promise<Locator> {
    return recipe(id).open(page);
}

/** Close dialog `id` and undo what its recipe left behind */
export async function closeDialog(page: Page, id: string) {
    const r = recipe(id);
    if (r.close) await r.close(page);
}
