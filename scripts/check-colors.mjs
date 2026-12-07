#!/usr/bin/env node
// Architecture guard: colour literals (ADR 005). Colours live in client/src/style/palette.scss
// and reach components as tokens (--bg-1, --accent…) or Quasar's brand colours. A new hex colour
// in a component or stylesheet fails. Files that had some when the rule came are listed in
// scripts/colors-baseline.json with their count then: it may shrink, never grow.
//
// Usage: node scripts/check-colors.mjs            check
//        node scripts/check-colors.mjs --update   lower the baseline after removing some (never raises it)

import { readdirSync, readFileSync, writeFileSync, statSync } from 'node:fs';
import { join, resolve, dirname, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const baselinePath = join(root, 'scripts', 'colors-baseline.json');
const SCAN = join(root, 'client', 'src');
const EXTS = ['.vue', '.scss', '.css'];
const LEGACY_EXTS = ['.vue', '.scss', '.css', '.ts'];
/** The one file allowed to hold colour literals */
const PALETTE = 'client/src/style/palette.scss';
/** #rgb, #rgba, #rrggbb, #rrggbbaa, not part of a word, an entity or a URL */
/** Quasar's greys (classes and color props) and the old surface class */
const LEGACY = /\b(?:text-grey-\d+|bg-darker)\b|(['"])grey-\d+\1/g;
const HEX = /(?<![\w&/])#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})\b/g;

function walk(dir, out = []) {
    for (const name of readdirSync(dir)) {
        if (name === 'node_modules' || name === 'generated') continue;
        const p = join(dir, name);
        if (statSync(p).isDirectory()) walk(p, out);
        else out.push(p);
    }
    return out;
}

const baseline = JSON.parse(readFileSync(baselinePath, 'utf8'));
const update = process.argv.includes('--update');
const errors = [];
const next = {};
const seen = new Set();

for (const abs of walk(SCAN)) {
    const rel = relative(root, abs).split(sep).join('/');
    if (LEGACY_EXTS.some(e => abs.endsWith(e))) {
        const legacy = readFileSync(abs, 'utf8').match(LEGACY);
        if (legacy) errors.push(`${rel}: ${[...new Set(legacy)].join(', ')}. Use the classes wl-text-1/2/3 and wl-bg-1, or color='wl-1|wl-2|wl-3|raised' (style/app.scss).`);
    }
    if (!EXTS.some(e => abs.endsWith(e))) continue;
    if (rel === PALETTE) continue;
    const count = (readFileSync(abs, 'utf8').match(HEX) ?? []).length;
    if (count === 0) continue;
    seen.add(rel);
    const allowed = baseline[rel] ?? 0;
    if (count > allowed) {
        errors.push(`${rel}: ${count} hex colours, allowed ${allowed}. Use a token (style/tokens.scss) or add the colour to style/palette.scss.`);
        if (allowed) next[rel] = allowed;
    } else {
        next[rel] = count;
    }
}

const stale = Object.keys(baseline).filter(k => !seen.has(k) || next[k] < baseline[k]);
if (update) {
    writeFileSync(baselinePath, JSON.stringify(Object.fromEntries(Object.entries(next).sort()), null, 4) + '\n');
    console.log(`colors-baseline.json: ${Object.keys(next).length} files`);
} else if (stale.length) {
    errors.push(`colors-baseline.json is above the real count of: ${stale.join(', ')}. Run node scripts/check-colors.mjs --update.`);
}

if (errors.length) {
    console.error(errors.join('\n'));
    process.exit(1);
}
console.log('colours ok');
