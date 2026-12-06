import { describe, expect, it } from 'vitest';
import { Settings } from './settings';

describe('Settings', () => {
    // Bug: on a first run there is no settings file, so `fromJson` never ran and the tool profile
    // lists stayed empty until each tool screen was opened: Standardize had no profile to pick
    it('has a Default profile of each tool before any settings were saved', () => {
        const s = new Settings();
        for (const list of [s.renamerProfiles, s.loudnessProfiles, s.converterProfiles, s.analyzerProfiles]) {
            expect(list.map(p => p.name)).toEqual(['Default']);
        }
        expect(s.converterProfiles[0].config).not.toBe(s.converter);
    });
});
