#!/usr/bin/env node
// Architecture guard: file size. A file over its limit is a sign it does two jobs (CLAUDE.md,
// "Changing the app while keeping this quality"). New files must stay under the limit. Files that
// were already over it are listed in scripts/size-baseline.json with their size then: they may
// shrink, never grow.
//
// Rust counts production code only (up to the first top-level `#[cfg(test)]`).
//
// Usage: node scripts/check-size.mjs            check
//        node scripts/check-size.mjs --update   lower the baseline after a file shrank (never raises it)

import { readdirSync, readFileSync, writeFileSync, statSync } from 'node:fs';
import { join, resolve, dirname, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const baselinePath = join(root, 'scripts', 'size-baseline.json');

const RULES = [
    { dir: 'crates', ext: '.rs', limit: 800, skip: /[/\\](target|tests|benches)[/\\]/ },
    { dir: 'client/src', ext: '.vue', limit: 600, skip: null },
    { dir: 'client/src', ext: '.ts', limit: 800, skip: /[/\\]generated[/\\]|\.spec\.ts$|\.d\.ts$/ },
];

function walk(dir, out = []) {
    for (const name of readdirSync(dir)) {
        if (name === 'node_modules' || name === 'target' || name === 'dist') continue;
        const p = join(dir, name);
        if (statSync(p).isDirectory()) walk(p, out);
        else out.push(p);
    }
    return out;
}

function countLines(path) {
    const lines = readFileSync(path, 'utf8').split('\n');
    if (path.endsWith('.rs')) {
        const cut = lines.findIndex(l => l.startsWith('#[cfg(test)]'));
        if (cut >= 0) return cut;
    }
    return lines.length;
}

const baseline = JSON.parse(readFileSync(baselinePath, 'utf8'));
const update = process.argv.includes('--update');
const errors = [];
const next = {};
const seen = new Set();

for (const rule of RULES) {
    for (const abs of walk(join(root, rule.dir))) {
        if (!abs.endsWith(rule.ext) || (rule.skip && rule.skip.test(abs))) continue;
        const rel = relative(root, abs).split(sep).join('/');
        const lines = countLines(abs);
        const allowed = baseline[rel];
        seen.add(rel);
        if (allowed === undefined) {
            if (lines > rule.limit) errors.push(`${rel}: ${lines} lines, limit ${rule.limit}. Split it.`);
        } else if (lines > allowed) {
            errors.push(`${rel}: ${lines} lines, was ${allowed} (already over ${rule.limit}: it may shrink, never grow). Split it.`);
            next[rel] = allowed;
        } else if (lines > rule.limit) {
            next[rel] = lines;
        }
    }
}

const stale = Object.keys(baseline).filter(k => !seen.has(k) || next[k] === undefined || next[k] < baseline[k]);
if (update) {
    writeFileSync(baselinePath, JSON.stringify(Object.fromEntries(Object.entries(next).sort()), null, 4) + '\n');
    console.log(`size-baseline.json: ${Object.keys(next).length} files`);
} else if (stale.length) {
    errors.push(`size-baseline.json is above the real size of: ${stale.join(', ')}. Run node scripts/check-size.mjs --update.`);
}

if (errors.length) {
    console.error(errors.join('\n'));
    process.exit(1);
}
console.log('file sizes ok');
