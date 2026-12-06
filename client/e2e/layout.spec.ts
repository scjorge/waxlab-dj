// Layout check of every dialog (layout refactor, Phase 0): each dialog of e2e/dialogs.ts opens at
// two window sizes and the probe of e2e/layout.ts measures it. Report-only for now: the
// violations go to test-results/layout-report.json; Phase 4 makes migrated dialogs fail.
//
// 1024×700 is below the app's 1200×550 minimum: the viewport is set before the page loads, so the
// "window too small" notice (shown on resize) stays closed and the dialogs can be measured.
import { test } from '@playwright/test';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { closeDialog, DIALOGS, openDialog } from './dialogs';
import { measureLayout, type Violation } from './layout';

const SIZES = [{ width: 1400, height: 900 }, { width: 1024, height: 700 }];

interface Entry { id: string; file: string; viewport: string; violations: Violation[]; error?: string }
const report: Entry[] = [];

for (const size of SIZES) {
    test.describe(`layout ${size.width}×${size.height}`, () => {
        test.use({ viewport: size });
        for (const d of DIALOGS) {
            test(d.id, async ({ page }) => {
                test.skip(!d.open, d.reason);
                // The min-size notice is itself a dialog of a window resized below the minimum
                test.skip(d.id === 'app-min-size' && size.width < 1200, 'measured at the larger size');
                const entry: Entry = { id: d.id, file: d.file, viewport: `${size.width}x${size.height}`, violations: [] };
                report.push(entry);
                try {
                    const card = await openDialog(page, d.id);
                    entry.violations = await measureLayout(card);
                } finally {
                    await closeDialog(page, d.id);
                }
            });
        }
    });
}

test.afterAll(() => {
    const dir = join(process.cwd(), 'test-results');
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, 'layout-report.json'), JSON.stringify(report, null, 2));
});
