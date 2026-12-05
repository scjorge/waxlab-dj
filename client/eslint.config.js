// ESLint flat config. Blocking in CI since phase 6.7 (`pnpm run lint`, no errors and no warnings).
// Baseline history in docs/refactor/fases/fase-0-rede-seguranca.md and fase-6-frontend.md.
import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import pluginVue from 'eslint-plugin-vue';
import globals from 'globals';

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
        },
    },
);
