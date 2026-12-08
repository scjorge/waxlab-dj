#!/usr/bin/env node
// Architecture guard: test coverage only goes up (ADR 006). Every crate, and the groups below, has
// a floor in scripts/coverage-baseline.json: the line coverage it had when last raised. A change
// that lowers one by more than `tolerance` points fails; one that raises it by more than `stale`
// points asks for the floor to be raised. `minimum` holds fixed figures a group never goes under
// (waxlab-fs: the disk is what protects the user's files).
//
// The figures are the Linux CI's (`cargo llvm-cov --workspace --json --summary-only`): other
// systems run other code paths. The CI job uploads its report as the `coverage-report` artifact.
//
// Usage: node scripts/check-coverage.mjs <coverage.json>            check
//        node scripts/check-coverage.mjs <coverage.json> --update   raise the floors (never lowers one)

import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

/** Lines per group (each crate's `src`, and the named groups of the baseline) from a llvm-cov report */
export function groupLines(report, groups = {}) {
    const out = {};
    const add = (name, lines) => {
        const g = (out[name] ??= { count: 0, covered: 0 });
        g.count += lines.count;
        g.covered += lines.covered;
    };
    for (const file of report.data[0].files) {
        const m = file.filename.replace(/\\/g, '/').match(/\/crates\/([^/]+)\/src\/(.+)$/);
        if (!m) continue; // tests, benches, build scripts, dependencies
        const [, crate, path] = m;
        add(crate, file.summary.lines);
        for (const [name, g] of Object.entries(groups)) {
            if (g.crate === crate && !new RegExp(g.exclude ?? '^$').test(path)) add(name, file.summary.lines);
        }
    }
    return Object.fromEntries(
        Object.entries(out).map(([k, v]) => [k, v.count ? Math.floor((1000 * v.covered) / v.count) / 10 : 100]),
    );
}

/** What fails, and the floors after an update (raised, never lowered) */
export function check(current, baseline) {
    const { floor = {}, minimum = {}, tolerance = 0.3, stale = 1 } = baseline;
    const errors = [];
    const raised = { ...floor };
    for (const [name, pct] of Object.entries(current)) {
        const was = floor[name];
        if (was === undefined) errors.push(`${name}: ${pct}% has no floor yet. Add it with --update.`);
        else if (pct < was - tolerance) errors.push(`${name}: ${pct}% of lines covered, was ${was}%. Add the tests that went missing.`);
        else if (pct > was + stale) errors.push(`${name}: ${pct}% of lines covered, its floor is ${was}%. Raise it with --update.`);
        if (minimum[name] !== undefined && pct < minimum[name]) errors.push(`${name}: ${pct}% of lines covered, never under ${minimum[name]}%.`);
        raised[name] = Math.max(was ?? 0, pct);
    }
    for (const name of Object.keys(floor)) {
        if (current[name] === undefined) {
            errors.push(`${name}: not in the report (a crate removed or renamed?). Update with --update.`);
            delete raised[name];
        }
    }
    return { errors, floor: Object.fromEntries(Object.entries(raised).sort()) };
}

function main() {
    const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
    const baselinePath = join(root, 'scripts', 'coverage-baseline.json');
    const reportPath = process.argv.slice(2).find(a => !a.startsWith('--'));
    if (!reportPath) {
        console.error('Usage: node scripts/check-coverage.mjs <coverage.json> [--update]');
        process.exit(2);
    }
    const baseline = JSON.parse(readFileSync(baselinePath, 'utf8'));
    const current = groupLines(JSON.parse(readFileSync(reportPath, 'utf8')), baseline.groups);
    for (const [name, pct] of Object.entries(current).sort()) {
        console.log(`${name.padEnd(28)} ${String(pct).padStart(5)}%   floor ${baseline.floor?.[name] ?? '-'}%`);
    }
    const { errors, floor } = check(current, baseline);
    if (process.argv.includes('--update')) {
        // Only the floors that rose (or are new) change; a lower figure keeps the old floor
        writeFileSync(baselinePath, JSON.stringify({ ...baseline, floor }, null, 4) + '\n');
        const left = errors.filter(e => /never under|went missing/.test(e)); // an update does not hide a drop
        if (left.length) {
            console.error(left.join('\n'));
            process.exit(1);
        }
        console.log('coverage-baseline.json updated');
        return;
    }
    if (errors.length) {
        console.error(errors.join('\n'));
        process.exit(1);
    }
    console.log('coverage ok');
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
