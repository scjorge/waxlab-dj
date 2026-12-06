// ESLint flat config. Blocking in CI since phase 6.7 (`pnpm run lint`, no errors and no warnings).
import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import pluginVue from 'eslint-plugin-vue';
import globals from 'globals';
import { layoutConfigs } from './layout-rules.js';

export default tseslint.config(
    { ignores: ['dist/**', 'node_modules/**', 'src/generated/**'] },
    js.configs.recommended,
    ...tseslint.configs.recommended,
    ...pluginVue.configs['flat/essential'],
    {
        files: ['**/*.{ts,vue}'],
        languageOptions: {
            globals: { ...globals.browser },
            parserOptions: { parser: tseslint.parser, extraFileExtensions: ['.vue'] },
        },
        rules: {
            // Existing code relies heavily on `any`; tracked, not blocking yet
            '@typescript-eslint/no-explicit-any': 'off',
            '@typescript-eslint/no-unused-vars': ['error', { argsIgnorePattern: '^_', varsIgnorePattern: '^_', caughtErrors: 'none' }],
            // `catch (_) {}` is how the code says "best effort" (localStorage, optional APIs)
            'no-empty': ['error', { allowEmptyCatch: true }],
            'vue/multi-word-component-names': 'off',
            // Notifications go through scripts/notify.ts, so where they show and how each tone looks
            // stays in one place
            'no-restricted-syntax': ['error',
                {
                    selector: "CallExpression[callee.object.name='Notify'][callee.property.name='create']",
                    message: 'Use notify() from scripts/notify.ts',
                },
                {
                    selector: "CallExpression[callee.property.name='notify'][callee.object.name=/^\\$?q$/]",
                    message: 'Use notify() from scripts/notify.ts',
                },
            ],
        },
    },
    // Layout rules (ADR 001, CLAUDE.md "Layout"): dialogs, toggles, gutters and inline styles, in
    // every component
    ...layoutConfigs(),
);
