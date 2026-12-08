# WaxLab DJ — guide for development sessions

## Product premise

**Never lose, corrupt or wrongly overwrite a user's file, on Windows, macOS or Linux.** The
architecture and the tests guarantee this premise; it does not rely on manual review. Every change
keeps that guarantee: a change that weakens one of the rules below is wrong, even if it works.

## Architecture

Layers (*ports and adapters*). Dependencies point inward only: the interface calls the application,
the application uses the domain and the ports, and the adapters implement the ports. The domain
does not know that a disk, ffmpeg, SQLite or a websocket exist.

| Layer | Crates | What goes there |
|---|---|---|
| Interface | `waxlab-ui` (axum, websocket, HTTP streaming), `waxlab-dj`, `waxlab-dj-cli` | **Thin** handlers: deserialize the action, call the use case, no business rules |
| Application | `waxlab-app` (one module per feature), `waxlab-transfer` | Use cases; `JobRunner`/`JobToken` (`jobs.rs`) for long work: one at a time, stop, progress |
| Domain | `waxlab-tag` (model), `waxlab-renamer`, `waxlab-loudness` (core) | Pure rules, testable without IO |
| Ports + adapters | `waxlab-fs`, `waxlab-media`, `waxlab-player`, `waxlab-platforms`, `waxlab-stream`, … | Disk, ffmpeg, audio, network |
| Base | `waxlab-shared` (settings, logging, `http`), `waxlab-test-support` (tests only) | |

### Disk: only `waxlab-fs`

- The `FileSystem` trait (`fs.rs`) holds only primitives. The safe operations (`copy`, `move_`,
  `write_atomic`, `rename`, `create_dir_all`, `trash`, `delete_permanently`, `unique_dest_path`)
  live in `ops.rs` and run on `&dyn FileSystem`: `RealFs` in production, `FaultFs` in tests.
  `FaultFs` fails at any step and simulates a power loss.
- There is one conflict policy, `Conflict`: `Skip`, `Replace` (atomic) or `KeepBoth`
  (`song (copy).mp3`). Folders are always merged.
- Invariants every operation keeps, at any point of failure:
  1. Either the original is intact **or** the complete result exists. Never a half-written file
     under the final name.
  2. Nothing is overwritten unless asked. Overwriting is atomic: the old file goes away only after
     the new one is complete and `fsync`ed.
  3. Folders are merged, never replaced whole.
  4. `same_file` uses the real identity (inode or file index). A case-only rename works on
     case-insensitive disks.
  5. Moving across drives = copy, verify, and only then delete the source.
  6. Temporary files are hidden and recognizable (`is_safe_rewrite_temp`), and they get cleaned up.
  7. Errors are typed (`FsError`) and become clear messages.

### Formats and processes: only `waxlab-media`

- `waxlab_media::formats::FORMATS` is the **only** format table (extensions, mime, tag family,
  lossless, native decoding). Use the `is_supported(ext)` and `is_taggable(ext)` views. Never write
  an extension list anywhere else.
- ffmpeg runs only through the `Transcoder`, capture or streaming. Every child process starts with
  `waxlab_media::command` and waits with `output_with_timeout`. The network goes through
  `waxlab_shared::http` (with timeouts).

### Typed contract between frontend and backend

- Each `waxlab-app` feature has an event enum (`#[serde(tag = "action")]`) and each handler has an
  `Action` enum, all with the `TS` derive (`ts-rs`). Never build events with `json!`.
- `client/src/generated/protocol.ts` is generated and checked by the `waxlab-ui` test
  `protocol_bindings`. Changed a message? Run that test with `WL_UPDATE_BINDINGS=1` and commit the
  generated file. Never edit it by hand. An untyped payload is `unknown`, never `any`.
- In the client, use the typed `send` and `on` (`scripts/protocol.ts`), and `useServerEvent(s)` in
  views (they unsubscribe on their own).

### Errors and concurrency

- Errors per crate with `thiserror` (`FsError`, `MediaError`, `TagError`, `AppError`…). `anyhow`
  only at the edge. Every error shown to the user maps to an i18n key with data (`translateError`).
- No `unwrap`/`expect` in production code (`deny` in each crate's `lib.rs`). Locks without
  poisoning (`parking_lot` or `PoisonError::into_inner`), never held across `.await`.
- Background tasks handle panics and `JoinError` and tell the user with an error event instead of
  dying silently.
- No wait without a deadline (network, external process). No personal paths in logs above `debug`.

### Frontend (`client/src`, Vue 3 + Quasar + TypeScript)

| Folder | Role |
|---|---|
| `views/` | Screens: assemble components and wire stores. No logic that could be tested outside the DOM |
| `components/<area>/` | Components by area (`tools/`, `help/`, `edit/`, `playlists/`, `quicktag/`…) |
| `stores/` | State per area, as ES modules (`ref`s + actions + `registerXEvents()`). New code imports from here |
| `logic/` | Pure functions (sorting, filtering, counting, models), always with a `*.spec.ts` |
| `composables/`, `scripts/` | Reusable hooks; protocol, events, utilities (`canvas.ts`, `dragWidth.ts`…) |
| `i18n/en`, `i18n/pt-BR` | Translations per feature. Every key exists in both languages (`i18n.spec.ts` checks) |
| `generated/` | Generated contract. Do not edit |

`$1t` (`scripts/onetagger.ts`) is only a facade over the stores, kept for compatibility. New code
should not depend on it.

### Layout

Values come from `client/src/style/tokens.scss` (ADR 001; the migration plan is in git history,
`docs/refactor/layout/` up to commit `418819e`).

- A dialog has one of five widths, `width: min(var(--dialog-sm|md|lg|xl|2xl), 92vw)`, never `min-width`,
  and its body scrolls only vertically. Build dialogs and forms from `components/ui/` (`WlDialog`,
  `WlFormGrid`, `WlSegmented`, `WlSection`, `WlPathText`, `WlSlider`; gallery at `/ui-gallery`).
- Side-by-side fields: a grid or flex with `gap` (`--form-gap`). No `q-col-gutter-*` / `q-gutter-*`
  anywhere (their negative margins become sideways scroll): `wl-gap-*` on a flex row, `wl-stack-*`
  on a block (`style/app.scss`).
- Toggles are `WlSegmented`: full width with equal segments, `--control-h` tall, never `spread`
  (`inline` only in toolbars and centred tool forms, where full width would stretch them). One
  density per form. Long text (paths, names) gets `min-width: 0` and an ellipsis.
- No pixel values in inline styles, and no constant `:style` string: tokens (`--page-*`,
  `--field-*`, `--menu-*`… and their `wl-*` classes), or scoped CSS with a comment saying why.
- Every visual change comes with before/after screenshots taken with Playwright against the
  release binary, never by asking the user to look.

## Changing the app while keeping this quality

**Spec first, for a feature that touches user files or adds a flow.** Before any code, write a
short spec in `docs/specs/<feature>.md` (half a page, from `docs/specs/TEMPLATE.md`): what the user
can do, the expected behavior including the failure cases (disk full, cancel midway, the file
already exists, each OS), and which layers it touches. Agree on it with the user, then turn each
acceptance criterion into a test. Once the feature is merged, the tests are the living spec: the
spec file is not kept up to date afterwards, it records what was agreed. Visual tweaks and small
fixes need no spec.

**Decision record, for an architecture decision** (a new crate, a new rule, a layer change, a
library swap): a short ADR in `docs/decisions/NNN-<title>.md` (context, decision, consequences).
It records *why*, which the code cannot show. Few per year.

**New feature** (in this order):

1. A use case in `waxlab-app/src/<feature>.rs`, with a typed event enum, using `waxlab-fs` and
   `waxlab-media`. Long work goes through the `JobRunner`.
2. Use-case tests with `FaultFs` / a fake `Transcoder`, covering a failure midway and cancellation,
   besides the happy path.
3. A thin handler in `waxlab-ui/src/handlers/<feature>.rs` and the regenerated contract.
4. Frontend: state in `stores/`, pure logic in `logic/` (with a spec), small components, texts in
   `i18n/en` and `i18n/pt-BR`.
5. A Playwright e2e test if it is a critical flow.

**Bug:** first the failing test, then the fix. The test says which bug it prevents (comment or
name). Older tests cite `R-0xx` IDs from the refactor's regression log, which lives in git history
(`docs/refactor/regressoes.md`, up to commit `fea736e`).

**No repetition:** before copying a block, look for what exists and reuse it. Examples:
`ToolRunSetup`, `ToolProfileFooter`, `QtToolProgress`, `HelpRow`/`HelpOpt`/`HelpKey`,
`PlaylistMenuItem`, `EditFxKnob`, `logic/keys.ts`, `scripts/dragWidth.ts`, `waxlab-app/volumes.rs`
and the `cover_types!` macro. Lists of alike items (toggles, menus, sliders) are data with a
`v-for`. If the same code appears twice, it becomes a component or a function.
`scripts/check-duplication.sh` measures it with `jscpd` (today frontend ~0.2%, Rust ~0.1%) and CI
fails above 0.5% / 0.3%. When it fails, merge the copies; do not raise the threshold.

**Help pages:** one layout, with the text in both languages side by side:
`{{ tr('English', 'Português') }}` (`components/help/helpText.ts`). Use the `Help*` components.

**Size:** Rust files over 800 lines (production code), Vue components over 600 and TypeScript
files over 800 fail `scripts/check-size.mjs` in CI. Files that were already bigger are in
`scripts/size-baseline.json`: they may shrink, never grow. After shrinking one, run
`node scripts/check-size.mjs --update` (it only lowers the baseline). Functions over ~80 lines are a
sign to split (clippy `too_many_lines`).

**Refactoring** does not change visible behavior. Prove it: `visual.spec.ts` screenshots or
before/after screenshots, and identical rendered HTML when possible.

**Comments and commits** in English, describing the code and what changed for the user.

## What the build blocks (do not work around it)

- Layers: `crates/waxlab-test-support/tests/architecture.rs` gives each crate a layer and fails
  when a dependency points outward, when `waxlab-test-support` is a normal dependency, or when
  `axum`/`tokio` show up outside their layer. A new crate needs a layer there.
- `clippy.toml` → `disallowed-methods`: disk-changing `std::fs`, `trash`,
  `Command::new/output/status` and direct `reqwest`. A real exception needs
  `#[allow(clippy::disallowed_methods)]` with a `// fs-exempt: <reason>` comment. CI runs
  `-D clippy::disallowed_methods -D clippy::await_holding_lock`.
- `deny(clippy::unwrap_used, clippy::expect_used)` in the crates.
- `cargo fmt --check`, ESLint with `--max-warnings 0`, vue-tsc, the contract test and coverage:
  `waxlab-fs` ≥ 95% with its own tests, and every crate keeps the line coverage of
  `scripts/coverage-baseline.json` (`scripts/check-coverage.mjs`, ADR 006; the `waxlab-app` file
  use cases never under 80%). Coverage only goes up: when CI asks, raise the floors with
  `node scripts/check-coverage.mjs coverage.json --update` (the `coverage-report` artifact of the
  Linux CI). Never lower a floor or widen the tolerance.
- File size, duplication and colour literals: the `Architecture guards` CI job
  (`scripts/check-size.mjs`, `scripts/check-duplication.sh`, `scripts/check-colors.mjs`). Colours
  live only in `client/src/style/palette.scss` and reach components as tokens (ADR 005); a canvas
  reads them with `token()` (`scripts/canvas.ts`). Quasar's greys (`text-grey-*`, `color='grey-*'`)
  and `bg-darker` are refused too: use `wl-text-1/2/3`, `wl-bg-1` or `color='wl-1|wl-2|wl-3|raised'`.
- Layout (`client/layout-rules.js`, in ESLint): no raw `q-dialog` / `q-btn-toggle` outside
  `components/ui/`, no `spread`, no gutter classes, no inline `px` sizes or spacing and no constant
  `:style`, in every component, with no exemption list.
  `e2e/layout.spec.ts` fails on any layout finding in any dialog of `e2e/dialogs.ts`.
- CI (`.github/workflows/ci.yml`): tests on `windows-2022`, `macos-latest` and `ubuntu-24.04`, with
  ffmpeg installed. Tests that need ffmpeg fail in CI instead of skipping.

## Build and tests

macOS:

```bash
cd client && npx vue-tsc --noEmit -p . && npx eslint --max-warnings 0 src && npx vitest run && npx vite build && cd ..
touch crates/waxlab-ui/src/lib.rs   # the frontend is embedded in the binary
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo build --release -p waxlab-dj --offline
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo test --workspace --release --offline
cargo fmt --all
cd client && npx playwright test   # e2e against the release binary, with an isolated HOME
```

Linux and Windows: `scripts/test-all.sh linux` uses the `waxlabdj-builder:amd64` Docker image and
the cache volumes of `scripts/build.sh`. For Windows without running tests, use `cargo xwin check
--target x86_64-pc-windows-msvc` in the same container. `scripts/test-all.sh windows` installs Wine
in the container: run it only if the user asks.

Coverage (macOS figures differ a little from the Linux CI's): `cargo llvm-cov clean --workspace &&
cargo llvm-cov --workspace --json --summary-only --output-path target/coverage.json && node
scripts/check-coverage.mjs target/coverage.json` (needs `SDKROOT` as above and `cargo install
cargo-llvm-cov`; without the clean, test binaries of an older build skew the figures).

Architecture guards: `node scripts/check-size.mjs`, `node scripts/check-colors.mjs`,
`scripts/check-duplication.sh` (the latter
runs `npx jscpd`, which downloads it on first use).

A change is done only when vue-tsc, ESLint, vitest, Playwright, the Rust tests, clippy, fmt and the
architecture guards pass locally and CI is green on all 3 systems.

## Test isolation (mandatory)

- Never use the user's real database or settings: backend and tests run with a temporary `HOME`.
- Never read from or write to the user's external drives.
- Test audio files are generated with ffmpeg in a temporary directory. Never open personal files.
- Audio always goes to the system's default output.
