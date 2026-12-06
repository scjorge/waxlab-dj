import { defineConfig } from 'vitest/config';
import vue from '@vitejs/plugin-vue';

export default defineConfig({
    plugins: [vue()],
    // Node resolves Quasar to its server build, which can't mount components in a DOM: the
    // component specs (components/ui/*.spec.ts) need the browser build
    resolve: { alias: [{ find: /^quasar$/, replacement: 'quasar/dist/quasar.client.js' }] },
    test: {
        environment: 'happy-dom',
        include: ['src/**/*.spec.ts'],
        server: { deps: { inline: ['quasar'] } },
    },
});
