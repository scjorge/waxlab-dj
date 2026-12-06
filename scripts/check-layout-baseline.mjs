#!/usr/bin/env node
// Architecture guard: the layout baseline (docs/refactor/layout, Phase 4). client/layout-baseline.json
// lists, per layout check, the files that broke it when the check came in (client/layout-rules.js).
// It may shrink, never grow:
//   - a file listed for a check it no longer breaks must leave the list (run with --update);
//   - a file in the list that isn't in the base branch's list fails (no new exemptions).
//
// Usage: node scripts/check-layout-baseline.mjs                 check (base: $LAYOUT_BASE or origin/develop)
//        node scripts/check-layout-baseline.mjs --base <ref>    check against another commit
//        node scripts/check-layout-baseline.mjs --update        drop the files that no longer break their check
// Needs the client's dependencies (cd client && pnpm install).

import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const client = join(root, 'client');
const baselinePath = join(client, 'layout-baseline.json');
const args = process.argv.slice(2);
const update = args.includes('--update');
const baseRef = args.includes('--base') ? args[args.indexOf('--base') + 1] : (process.env.LAYOUT_BASE || 'origin/develop');

// Lint every component with no exemption: what each file really breaks today
process.env.WL_LAYOUT_BASELINE = 'none';
const { ESLint } = createRequire(join(client, 'package.json'))('eslint');
const { CHECKS } = await import(pathToFileURL(join(client, 'layout-rules.js')).href);
const results = await new ESLint({ cwd: client }).lintFiles(['src/**/*.vue']);
const breaks = Object.fromEntries(CHECKS.map((c) => [c.key, new Set()]));
for (const r of results) {
    const file = relative(client, r.filePath).split(sep).join('/');
    for (const m of r.messages) {
        const check = CHECKS.find((c) => c.rule === m.ruleId && m.message === (c.option.message ?? m.message));
        if (check) breaks[check.key].add(file);
    }
}

const baseline = JSON.parse(readFileSync(baselinePath, 'utf8'));
const errors = [];

// Only what still breaks its check stays (and nothing is ever added)
const next = Object.fromEntries(CHECKS.map((c) => [c.key, (baseline[c.key] ?? []).filter((f) => breaks[c.key].has(f)).sort()]));
const stale = CHECKS.flatMap((c) => (baseline[c.key] ?? []).filter((f) => !breaks[c.key].has(f)).map((f) => `${c.key}: ${f}`));

if (update) {
    writeFileSync(baselinePath, JSON.stringify(next, null, 4) + '\n');
    const n = Object.values(next).reduce((a, l) => a + l.length, 0);
    console.log(`layout-baseline.json: ${n} exemptions (${stale.length} removed)`);
    process.exit(0);
}
if (stale.length) {
    errors.push(`layout-baseline.json lists files that no longer break their check: ${stale.join(', ')}.\nRun node scripts/check-layout-baseline.mjs --update.`);
}

// No exemption the base branch doesn't have
let base = null;
try {
    base = JSON.parse(execFileSync('git', ['show', `${baseRef}:client/layout-baseline.json`], { cwd: root, stdio: ['ignore', 'pipe', 'ignore'] }).toString());
} catch {
    console.log(`(no layout-baseline.json at ${baseRef}: growth not checked)`);
}
if (base) {
    const added = CHECKS.flatMap((c) => (baseline[c.key] ?? []).filter((f) => !(base[c.key] ?? []).includes(f)).map((f) => `${c.key}: ${f}`));
    if (added.length) {
        errors.push(`layout-baseline.json gained exemptions that ${baseRef} doesn't have: ${added.join(', ')}.\nFix the layout instead (docs/refactor/layout/01-target.md); the baseline only shrinks.`);
    }
}

if (errors.length) {
    console.error(errors.join('\n'));
    process.exit(1);
}
console.log('layout baseline ok');
