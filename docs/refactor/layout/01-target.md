# Target: the layout system

Where the refactor ends. Phases 1–2 build it, Phase 4 enforces it, Phases 3, 5 and 6 move the code
onto it. When a phase changes a decision here, update this file in the same commit and say why in
the execution notes (or in an ADR, for a rule change).

## 1. Tokens (`client/src/style/tokens.scss`)

The existing scales stay (type, spacing 2 / 4 / 8 / 12 / 16 / 24 / 32, radii, buttons). Phase 1
adds what the bug showed was missing:

| Token | Value | Use |
|---|---|---|
| `--control-h` | 32 px | Height of a dense control: input, select, toggle segment, `md dense` button |
| `--control-h-sm` | 24 px | Controls in dense toolbars and readouts |
| `--form-gap` | `var(--space-3)` (8 px) | Gap between fields of a form grid |
| `--section-gap` | `var(--space-4)` (12 px) | Gap between sections of a dialog body |
| `--dialog-sm` | 400 px | Confirmations, one or two fields |
| `--dialog-md` | 480 px | Forms (most dialogs: tool dialogs, export, playlist) |
| `--dialog-lg` | 640 px | Forms with tables or many fields (smart rules, manual tag) |
| `--dialog-xl` | 800 px | Pickers and viewers (track picker, spectrogram) |
| `--dialog-2xl` | 960 px | Wide viewers (image picker, dev tools, help) |
| `--dialog-max-h` | 80vh | Highest a dialog body grows before it scrolls |

Values are proposals for Phase 1 to confirm against the inventory (today's widths cluster at
380–460, 570–650 and 720–780; the 2xl size was added in Phase 1 for the viewers at 900–980). Every
dialog width is one of the five tokens, always as
`width: min(var(--dialog-*), 92vw)`, never `min-width`.

## 2. Components (`client/src/components/ui/`)

Small, documented, with a spec each. Names start with `Wl` so they are easy to find and to allow in
the lint rules. They wrap Quasar; they don't replace it.

### `WlDialog`

The frame of every dialog.

```vue
<WlDialog v-model='open' :title='t("edit.exportMixdown")' size='md' :persistent='busy'>
    …body…
    <template #actions>
        <q-btn flat no-caps :label='t("common.cancel")' v-close-popup />
        <q-btn unelevated no-caps color='primary' text-color='black' :label='…' @click='…' />
    </template>
</WlDialog>
```

- Props: `modelValue`, `title`, `size: 'sm' | 'md' | 'lg' | 'xl' | '2xl'` (default `md`), `persistent`,
  `closable` (default true; hidden while `persistent`), optional `icon` and `iconColor` (default
  `primary`; the smart rules keep their amber wand, batch 5.2).
- Slots: default (body), `actions` (footer, aligned right), `header-extra` (next to the title),
  `title` (replaces the title text: the tool dialogs' two-line header, batch 5.1). Prop `separator`
  (default true) draws the line under the header.
- Body: `display: flex; flex-direction: column; gap: var(--section-gap)`,
  `max-height: var(--dialog-max-h)`, `overflow-y: auto; overflow-x: hidden`, and
  `> * { min-width: 0 }`. **The body never scrolls sideways**, whatever is put in it.
- Look: `bg-dark`, `--radius-md`, the header and footer separated as today's dialogs do.
- Other attributes and listeners (`@show`, `@hide`, `@escape-key`…) pass through to `q-dialog`;
  `show()` and `hide()` are exposed, so a Dialog plugin component (`useDialogPluginComponent`)
  can use `<WlDialog ref='dialogRef' @hide='onDialogHide'>` (ExitDialog, DevTools, PlatformsRepo).

### `WlFormGrid`

Fields side by side, with `gap` instead of gutters.

```vue
<WlFormGrid :cols='2'>
    <q-select … />
    <q-select … />
    <q-input class='wl-span-all' … />
</WlFormGrid>
```

- Props: `cols: 1 | 2 | 3` (default 2), `align: 'start' | 'center'` (default `start`).
- CSS: `display: grid; gap: var(--form-gap)` and `grid-template-columns: repeat(auto-fill,
  minmax(max(--wl-col-min, (100% - gaps) / cols), 1fr))`: `cols` columns while each is at least
  `--wl-col-min` (120 px) wide, fewer down to one when the grid is narrower. *Phase 2 decision:*
  the plan's "below 520 px of dialog width" would have collapsed every `md` dialog (480) to one
  column; this rule needs no media or container query and keeps three columns in an `md` body.
- `.wl-span-all` (global helper) makes a child take the full row.
- It doesn't change the height of the fields: dense Quasar fields stay 40 px (Phase 2 decision,
  see "Control heights" below).

### `WlSegmented`

The compact segmented toggle (what the export dialog's `exportToggle.css` does today).

```vue
<WlSegmented v-model='mode' :options='[{ value: "off", label: t("…") }, …]' />
```

- Props: `modelValue`, `options: { value, label, disable?, icon? }[]`, `dense` (uses
  `--control-h-sm`), `inline` (as wide as its labels, each segment its own width: for toolbars
  and the centred tool forms, where full width would stretch the control across the screen;
  batch 5.6), `toggleColor` (the chosen segment's colour, default `primary`; red / amber mark a
  destructive choice, as the converter's "delete originals"). `disable` and `class` pass through.
- Full width, equal segments, `--control-h` tall, labels on one line with an ellipsis, border and
  radius from the tokens. Wraps `q-btn-toggle`; other attributes (`data-test`) go to it.
- The ellipsis is on Quasar's label span: on the content box, a centred label is cut on both sides.

### `WlSection`

A labeled group inside a dialog body: the small caption title ("Normalize", "Render", "Tags") and
its content with `--form-gap` between them. Optional `collapsible` (wraps `q-expansion-item`,
closed unless `open`).

### `WlPathText`

A path or other long unbreakable text: monospace, one line, ellipsis, full value in a tooltip,
`min-width: 0`. Prop `keep: 'end' | 'start'` (default `end`: the file name stays visible, as
`…/edits/song.wav` from `logic/pathText.ts` `tailPath`, `segments` parts, default 3).

### `WlSlider`

Label, slider and value on one row (grid `110px minmax(0,1fr) minmax(22px,auto)`: the value column
keeps its width while the value changes), as in `EditExportOptions`. Props `label`, `min`, `max`,
`step` (1), `markers` (true).

### Control heights (Phase 2 decision)

`--control-h` (32 px) is the height of toggle segments (`WlSegmented`) and dense buttons. Dense
Quasar fields (`q-input`, `q-select`) keep Quasar's own 40 px: every form of the app uses them,
and bringing them to 32 px would change every screen for little gain. The layout probe checks
fields against 40 + 4 px (Phase 0).

### Gallery

`views/UiGallery.vue` (route `/ui-gallery`, linked from DevTools, F3) shows every component in a
dialog of each size with long labels, long paths and many options. The layout spec probes it at
`sm`, `md` and `2xl`, and `visual.spec.ts` keeps a baseline of the `md` one.

Phase 2 may add a component when two migrated dialogs need the same piece (CLAUDE.md, "No
repetition"), and records it here.

### Screen tokens (Phase 6)

The screens' recurring numbers, each with a `wl-*` class in `style/app.scss`:

| Token | Value | Class | Use |
|---|---|---|---|
| `--page-w` | 800 px | `wl-page` | The centred column of a tool screen (was 760–860) |
| `--page-col` | 720 px | `wl-page-col` | A narrower block inside it (was 725) |
| `--page-narrow` | 560 px | `wl-page-narrow` | Profile summary, hints (was 526–560) |
| `--section-line-w` | 512 px | `wl-line`, `wl-section-line` | The line above a tool section (was 513); `wl-section-line` adds `--space-7` on top |
| — | — | `wl-section-title` | A tool section's title, `--space-7` on top (was `.custom-margin`: 28 or 35 px, defined three times) |
| `--field-lg` / `md` / `sm` / `xs` | 320 / 240 / 192 / 120 px | `wl-field-*` | A lone field or toggle row (was 300–340, 240, 190–200, 110–120) |
| `--menu-sm` / `md` / `lg` | 180 / 220 / 260 px | `wl-menu-*` | Least width of a menu's list (was 170–180, 210–220, 240–280) |
| `--icon-slot` | 24 px | `wl-icon-slot` | The icon column of a menu item (was 22–28) |
| `--empty-text-w` | 440 px | `wl-empty-text` | The text of an empty state |

## 3. Rules

What the code follows. Phase 1 writes the short version into CLAUDE.md ("Layout" section).

1. **Dialogs use `WlDialog`.** Its size comes from the five tokens. No width on the `q-card`.
2. **Side-by-side fields use `WlFormGrid`** (or a grid/flex with `gap`). No `q-col-gutter-*` and no
   `q-gutter-*` anywhere (Phase 6.5). On an element that is already flex (`row`, `column`),
   `wl-gap-xs|sm|md` (global, `style/app.scss`) gives the same 4 / 8 / 16 px without negative
   margins: the drop-in replacement for `q-gutter-xs|sm|md` (batch 5.3); `wl-gap-x-*` /
   `wl-gap-y-*` for one axis, and `wl-stack-*` (`> * + * { margin-top }`) for `q-gutter-y-*` on
   a block element (Phase 6.5).
3. **Choices of 2–4 options use `WlSegmented`.** No raw `q-btn-toggle`, never `spread`.
4. **Long text** (paths, file names, URLs) uses `WlPathText` or `ellipsis` + `min-width: 0`.
5. **Numbers come from the tokens.** No constant `:style` string (Phase 6.5), and no pixel values in inline `style` for width, height, margin,
   padding or gap; a one-off value goes into the component's scoped CSS with a comment saying why.
6. **Controls in one form have one density**: all `dense` (the default for dialogs) and
   `--control-h` tall.
7. **Every dialog opens in a test** (`client/e2e/dialogs.ts`, Phase 0) and passes the layout check;
   the main ones have a visual baseline.

## 4. What the build checks (Phase 4)

| Check | Tool | Catches | Exemptions |
|---|---|---|---|
| Raw `q-dialog` and `q-btn-toggle` outside `components/ui/` | ESLint `vue/no-restricted-html-elements` | Dialogs and toggles not on the components | `client/layout-baseline.json` |
| `q-col-gutter-*`, `q-gutter-*` in any component outside `components/ui/` (dialog files only until Phase 6.5) | ESLint `vue/no-restricted-syntax` | Negative-margin spacing in scrolling areas | baseline |
| `spread` on `q-btn-toggle`; `style` with `px` for size or spacing; a constant `:style` string (every component since Phase 6.5) | ESLint `vue/no-restricted-static-attribute`, `vue/no-restricted-syntax` | Stretched toggles, one-off numbers | baseline |
| No sideways overflow, controls not taller than expected, dialog within the viewport | Playwright `e2e/layout.spec.ts` over every dialog of `e2e/dialogs.ts` | The bug of `0e953ca`, in any dialog | none once a dialog is migrated (report-only before) |
| Screenshots of the main dialogs | Playwright `e2e/visual.spec.ts` (macOS) | Any visual change, shown in review | — |
| Baseline only shrinks | `scripts/check-layout-baseline.mjs` in the `Architecture guards` CI job | New files added to the exemptions | — |

The layout check measures, for every element in the open dialog card:
`scrollWidth <= clientWidth + 1` on the card and every scrolling container; every
`.q-btn-toggle .q-btn` at most `--control-h + 4` px tall and every dense `.q-field__control` at most
44 px (Quasar's dense field is 40 px: see the Phase 0 notes; Phase 2 decides whether fields move to
`--control-h`); the card inside the viewport at 1400×900 and at 1024×700. The probe is
`client/e2e/layout.ts`; the dialogs it runs on are the recipes of `client/e2e/dialogs.ts`.
