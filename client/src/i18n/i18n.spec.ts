import { describe, expect, it } from 'vitest';
import { byFeature, FEATURES, messages, type AppLocale } from './index';

const LOCALES = Object.keys(byFeature) as AppLocale[];

/// Interface sources (not the dictionaries, not generated code, not tests)
const sources = Object.entries(import.meta.glob(['../**/*.ts', '../**/*.vue', '!../i18n/**', '!../generated/**', '!../**/*.spec.ts'], {
    query: '?raw', import: 'default', eager: true,
}) as Record<string, string>);

const placeholders = (s: string) => [...s.matchAll(/\{(\w+)\}/g)].map(m => m[1]).sort();
const prefixOf = (key: string) => key.split('.')[0];

describe('i18n (phase 6.4)', () => {
    it('every feature has the same keys in every language', () => {
        for (const feature of FEATURES) {
            const reference = Object.keys(byFeature.en[feature]).sort();
            for (const locale of LOCALES) {
                expect(Object.keys(byFeature[locale][feature]).sort(), `${locale}/${feature}`).toEqual(reference);
            }
        }
    });

    it('a translation has the same {placeholders} as the English text', () => {
        for (const locale of LOCALES) {
            for (const [key, text] of Object.entries(messages.en)) {
                expect(placeholders(messages[locale][key]), `${locale} ${key}`).toEqual(placeholders(text));
            }
        }
    });

    it('no text is empty', () => {
        for (const locale of LOCALES) {
            for (const [key, text] of Object.entries(messages[locale])) {
                expect(text.length > 0, `${locale} ${key}`).toBe(true);
            }
        }
    });

    it('a key lives in one feature file, together with every key of its prefix', () => {
        const featureOfPrefix = new Map<string, string>();
        const seen = new Map<string, string>();
        for (const feature of FEATURES) {
            for (const key of Object.keys(byFeature.en[feature])) {
                expect(seen.get(key), `${key} in ${feature}`).toBeUndefined();
                seen.set(key, feature);
                const owner = featureOfPrefix.get(prefixOf(key)) ?? feature;
                expect(owner, `prefix of ${key}`).toBe(feature);
                featureOfPrefix.set(prefixOf(key), feature);
            }
        }
        expect(seen.size).toBe(Object.keys(messages.en).length);
    });

    it('every key the interface asks for exists', () => {
        expect(sources.length).toBeGreaterThan(50);
        const missing: string[] = [];
        for (const [file, text] of sources) {
            // t('key') and t('prefix.' + x): a whole key must exist, a prefix must start some key
            for (const m of text.matchAll(/\bt\(\s*(['"])([^'"`$\s]+)\1(\s*\+)?/g)) {
                const [, , key, concat] = m;
                const ok = concat ? Object.keys(messages.en).some(k => k.startsWith(key)) : key in messages.en;
                if (!ok) missing.push(`${file}: ${key}`);
            }
            // t(`prefix.${x}`)
            for (const m of text.matchAll(/\bt\(\s*`([^`$]+)\$\{/g)) {
                if (!Object.keys(messages.en).some(k => k.startsWith(m[1]))) missing.push(`${file}: ${m[1]}…`);
            }
        }
        expect(missing).toEqual([]);
    });
});
