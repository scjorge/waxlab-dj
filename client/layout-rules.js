// Layout guards (docs/refactor/layout, Phase 4): the rules of 01-target.md §3 as ESLint rules, with
// the files that broke them when the guard came in listed in layout-baseline.json. A file there is
// exempt from that check only; the list may shrink, never grow (scripts/check-layout-baseline.mjs).
//
// Several checks share one ESLint rule (`spread` and inline pixels are both
// vue/no-restricted-static-attribute), and ESLint replaces a rule's options instead of merging
// them, so the exemptions can't be plain `ignores`: every file gets its own list of options.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));

/** `WL_LAYOUT_BASELINE=none` lints without exemptions (check-layout-baseline.mjs does) */
const baseline = process.env.WL_LAYOUT_BASELINE === 'none'
    ? {}
    : JSON.parse(readFileSync(join(here, 'layout-baseline.json'), 'utf8'));

function vueFiles(dir, out = []) {
    for (const name of readdirSync(dir)) {
        const p = join(dir, name);
        if (statSync(p).isDirectory()) vueFiles(p, out);
        else if (name.endsWith('.vue')) out.push(relative(here, p).split(sep).join('/'));
    }
    return out;
}

const ALL = vueFiles(join(here, 'src'));
const UI = (f) => f.startsWith('src/components/ui/');

const PX_STYLE = '/(^|;)\\s*((min-|max-)?(width|height)|margin(-[a-z]+)?|padding(-[a-z]+)?|(row-|column-)?gap)\\s*:[^;]*\\d(\\.\\d+)?px/';

/** Each check: its key in layout-baseline.json, the ESLint rule, the option it adds, the files it
 *  looks at */
export const CHECKS = [
    {
        key: 'q-dialog', rule: 'vue/no-restricted-html-elements',
        option: { element: ['q-dialog'], message: 'Use WlDialog (components/ui) for dialogs: one of the five sizes, a body that never scrolls sideways.' },
        files: ALL.filter((f) => !UI(f)),
    },
    {
        key: 'q-btn-toggle', rule: 'vue/no-restricted-html-elements',
        option: { element: ['q-btn-toggle'], message: 'Use WlSegmented (components/ui) for a choice of options: full width, --control-h tall.' },
        files: ALL.filter((f) => !UI(f)),
    },
    {
        key: 'gutter', rule: 'vue/no-restricted-syntax',
        option: {
            selector: "VAttribute[directive=false][key.name='class'][value.value=/(^|\\s)q-(col-)?gutter/]",
            message: 'No q-gutter-* / q-col-gutter-* (their negative margins scroll sideways in any scrolling area): use WlFormGrid, or wl-gap-* / wl-stack-* (style/app.scss).',
        },
        files: ALL.filter((f) => !UI(f)),
    },
    {
        key: 'toggle-spread', rule: 'vue/no-restricted-static-attribute',
        option: { key: 'spread', element: 'q-btn-toggle', message: 'No `spread` on toggles (it stretches the segments): use WlSegmented.' },
        files: ALL,
    },
    {
        key: 'inline-px', rule: 'vue/no-restricted-static-attribute',
        option: { key: 'style', value: PX_STYLE, message: 'No pixel sizes or spacing in inline styles: use the tokens (style/tokens.scss), or scoped CSS with a comment saying why.' },
        files: ALL,
    },
    {
        // A constant string bound to :style is a static style in disguise (the check above can't see it)
        key: 'style-literal', rule: 'vue/no-restricted-syntax',
        option: {
            selector: "VAttribute[directive=true][key.name.name='bind'][key.argument.name='style'] > VExpressionContainer > :matches(Literal, TemplateLiteral[expressions.length=0])",
            message: 'A constant :style is a static style: write it as style=\'…\' (tokens only) or a class.',
        },
        files: ALL,
    },
];

/** One flat-config block per file: the options of every check that applies to it */
export function layoutConfigs() {
    const rules = [...new Set(CHECKS.map((c) => c.rule))];
    return ALL.map((file) => ({
        files: [file],
        rules: Object.fromEntries(rules.map((rule) => {
            const options = CHECKS
                .filter((c) => c.rule === rule && c.files.includes(file) && !(baseline[c.key] ?? []).includes(file))
                .map((c) => c.option);
            return [rule, options.length ? ['error', ...options] : 'off'];
        })),
    }));
}
