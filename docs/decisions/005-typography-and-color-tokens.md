# 005. Typography and colour tokens

## Context

ADR 001 put sizes, spacing and dialog widths into `client/src/style/tokens.scss`, but colour and
type were left behind. The UI uses Dosis everywhere, a narrow display face that reads poorly at
small sizes and in dense tables, and in uppercase tabs. Colours come from three places: Quasar
variables (`$primary`, `$dark`), utility classes (`bg-darker`, `text-grey-*`) and about 70 loose
hex values in components. There is no motion scale, so transitions are ad hoc or missing.

## Decision

- **Inter** (variable, SIL OFL) becomes the UI font. It is **embedded** through the npm package
  `@fontsource-variable/inter` (latin subset, `wght` axis) and bundled by Vite into the binary, so
  the app works offline and needs no download at runtime. Numbers use
  `font-variant-numeric: tabular-nums`. **Dosis** stays only in the logo. The monospace stack stays
  for paths, tag codes and templates.
- Type scale 11 / 12 / 13 (body) / 15 / 18 / 24 / 32 px, weights 400–700. Uppercase only for small
  section labels.
- New tokens in `tokens.scss`, as CSS custom properties:
  - surfaces `--bg-0` … `--bg-3`, lines `--line`, `--line-strong`;
  - text `--text-1`, `--text-2`, `--text-3`;
  - accent `--accent`, `--accent-soft`; states `--ok`, `--warn`, `--err`;
  - waveform bands `--wave-low/mid/high` (Camelot key and playlist colours join with the
    components that show them, phase 2 of the plan);
  - radius `--radius-sm` 6 / `--radius-md` 10 / `--radius-lg` 14 / `--radius-pill`, shadows
    `--shadow-1/2`;
  - motion `--ease`, `--t-fast` (120 ms), `--t-med` (200 ms), `--t-slow` (320 ms), all zeroed
    under `prefers-reduced-motion`.
- Quasar's brand variables (`$primary`, `$dark`, `$dark-page`, `$positive`, `$negative`,
  `$warning`, `$info`) take the same values, so Quasar components and our tokens never disagree.
  The `notify` tones use those brand colours, so they follow the state tokens.
- Colour literals live only in `style/palette.scss` (Sass variables, no CSS output); `quasar.scss`
  and `tokens.scss` read them from there. Components use tokens only. A guard,
  `scripts/check-colors.mjs` (Architecture guards CI job), fails on a hex colour in any `.vue`,
  `.scss` or `.css` file of `client/src`. Files that had some when the rule came are listed in
  `scripts/colors-baseline.json`: their count may shrink, never grow, as with the file size
  baseline. (An ESLint warning would not do: the lint runs with `--max-warnings 0`.) Phase 6
  brought the baseline to zero files, so no hex colour is left outside the palette; colours that
  are data (a playlist's colour, the default accent stored in the settings) live in TypeScript
  next to the code that stores them. The same guard refuses Quasar's grey classes and props and
  the old `bg-darker`, replaced by the token classes `wl-text-1/2/3`, `wl-bg-1` and the colour
  names `wl-1/2/3` and `raised` for a component's `color` prop.

## Consequences

- Every screen changes look at once in phase 1 of the redesign; `visual.spec.ts` baselines are
  updated on purpose with before/after screenshots.
- Inter is wider than Dosis: the body drops from 14 to 13 px to keep density, and labels that
  were sized for Dosis are checked by `e2e/layout.spec.ts`.
- The binary grows by the font files (about 130 KB for the latin and latin-ext `wght` woff2) and
  loses five of the six Dosis weights.
- Old classes (`bg-darker`, `text-grey-*`) keep working, now fed by the tokens, and are removed
  screen by screen in phase 6.
- A light theme is out of scope, but surfaces and text as tokens leave the door open.
