// The coverage guard (scripts/check-coverage.mjs): run with `node --test scripts/`
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { check, groupLines } from './check-coverage.mjs';

const file = (filename, count, covered) => ({ filename, summary: { lines: { count, covered } } });
const report = (...files) => ({ data: [{ files }] });

test('lines are added up per crate, from src only, rounded down to a tenth', () => {
    const r = report(
        file('/w/crates/waxlab-fs/src/ops.rs', 3, 2),
        file('/w/crates/waxlab-fs/src/walk.rs', 3, 3),
        file('/w/crates/waxlab-fs/tests/faults.rs', 100, 0),
        file('C:\\w\\crates\\waxlab-app\\src\\lib.rs', 10, 10),
        file('/home/u/.cargo/registry/src/serde/lib.rs', 50, 0),
    );
    assert.deepEqual(groupLines(r), { 'waxlab-fs': 83.3, 'waxlab-app': 100 });
});

test('a group is one crate without the files it leaves out', () => {
    const r = report(file('/w/crates/waxlab-app/src/explorer.rs', 10, 9), file('/w/crates/waxlab-app/src/player.rs', 10, 0));
    const groups = { 'waxlab-app (files)': { crate: 'waxlab-app', exclude: '^(player)\\.rs$' } };
    assert.deepEqual(groupLines(r, groups), { 'waxlab-app': 45, 'waxlab-app (files)': 90 });
});

test('a drop past the tolerance fails, a small one does not', () => {
    const baseline = { floor: { a: 90, b: 90 }, tolerance: 0.3 };
    const { errors } = check({ a: 89.8, b: 89.6 }, baseline);
    assert.equal(errors.length, 1);
    assert.match(errors[0], /^b: 89.6% .* was 90%/);
});

test('a rise past `stale` asks for the floor to be raised, and --update raises it', () => {
    const { errors, floor } = check({ a: 92, b: 90.5 }, { floor: { a: 90, b: 90 }, stale: 1 });
    assert.deepEqual(errors, ['a: 92% of lines covered, its floor is 90%. Raise it with --update.']);
    assert.deepEqual(floor, { a: 92, b: 90.5 });
});

test('an update never lowers a floor', () => {
    assert.deepEqual(check({ a: 80 }, { floor: { a: 90 } }).floor, { a: 90 });
});

test('a fixed minimum fails even with the floor met', () => {
    const { errors } = check({ 'waxlab-fs': 94.9 }, { floor: { 'waxlab-fs': 94.9 }, minimum: { 'waxlab-fs': 95 } });
    assert.deepEqual(errors, ['waxlab-fs: 94.9% of lines covered, never under 95%.']);
});

test('a new crate needs a floor; a crate gone from the report leaves the baseline', () => {
    const { errors, floor } = check({ fresh: 50 }, { floor: { gone: 70 } });
    assert.equal(errors.length, 2);
    assert.match(errors[0], /^fresh: 50% has no floor yet/);
    assert.match(errors[1], /^gone: not in the report/);
    assert.deepEqual(floor, { fresh: 50 });
});
