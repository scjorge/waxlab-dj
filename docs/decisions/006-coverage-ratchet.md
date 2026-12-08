# 006. Test coverage only goes up, per crate

## Context

CI measured coverage in two places: `waxlab-fs` (>= 90% of lines) and the `waxlab-app` features
that touch files (>= 80%). The other crates were not measured, so their coverage could fall without
anyone noticing. A measurement of the whole workspace (December 2026) gave 62% of lines: about 96%
for `waxlab-fs` and `waxlab-media`, 70-85% for most domain crates, and 15-50% for the crates that
talk to a network service, an audio device or the window (`waxlab-platforms`, `waxlab-stream`,
`waxlab-autotag`, `waxlab-player`, `waxlab-ui`, `waxlab-dj`). One figure of 95% for everything
would take tests for about 15,000 lines, many of them needing recorded network fixtures first.

## Decision

- **`waxlab-fs` never goes under 95%** of its lines, with its own tests only (`fs-coverage` job):
  the disk is what protects the user's files.
- **A ratchet for every crate**: `scripts/coverage-baseline.json` holds each crate's line coverage
  (and the waxlab-app file features as a group, which also keep their fixed 80%). The `coverage`
  CI job measures the whole workspace on Linux and `scripts/check-coverage.mjs` fails when a figure
  falls more than 0.3 points under its floor, or rises more than 1 point over it (the floor must
  then be raised, so a gain is kept). `--update` only raises floors.
- The figures are Linux's: other systems run other code paths. The job uploads its report
  (`coverage-report`), which `--update` reads.
- The road to 95%: `waxlab-app`, `waxlab-export`, `waxlab-transfer` and `waxlab-tag` first (the
  ones that change files), then the rest as fixtures make it possible. A fixed minimum is added to
  the baseline when a crate reaches it.

## Consequences

- A change that removes tests, or adds code without them, fails CI with the crate and both figures.
- A change that adds tests may ask for `--update`; the floor it writes is the new commitment.
- Small run-to-run differences (timing-dependent paths) fit in the 0.3-point tolerance; a flaky
  figure larger than that is a test to make deterministic, not a tolerance to widen.
- The client (vitest) is not measured yet; that is a separate decision (`@vitest/coverage-v8`).
