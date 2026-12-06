// Library standardize (spec docs/specs/library-standardize.md): the profiles kept in the settings,
// the dialog and the Start that hands the run to the backend (it runs in the background, followed
// in the Background tasks panel).
import { Notify } from 'quasar';
import { ref } from 'vue';
import type { StandardizeScope } from '../generated/protocol';
import { buildRequest, newProfile, uniqueName, type StandardizeProfile, type ToolProfiles } from '../logic/standardize';
import { t } from '../scripts/i18n';
import { send, storeEvents } from './connection';
import { saveSettings, settings } from './settings';
import { busyWithJob, notifyStartedInBackground } from './toolJobs';

export const standardizeState = ref({
    open: false,
    scope: 'library' as StandardizeScope['kind'],
    folder: '',
});

/** The tool profiles a standardize profile can point at */
export function toolProfiles(): ToolProfiles {
    const s = settings.value;
    return {
        autotag: s.autoTaggerProfiles ?? [],
        analyzer: s.analyzerProfiles ?? [],
        renamer: s.renamerProfiles ?? [],
        converter: s.converterProfiles ?? [],
        loudness: s.loudnessProfiles ?? [],
    };
}

export function profiles(): StandardizeProfile[] {
    return settings.value.standardizeProfiles;
}

export function selectedProfile(): StandardizeProfile | null {
    return profiles().find(p => p.name === settings.value.standardizeProfile) ?? profiles()[0] ?? null;
}

export function selectProfile(name: string) {
    settings.value.standardizeProfile = name;
    saveSettings(false);
}

export function openStandardize() {
    standardizeState.value.open = true;
}

/** A new profile (a copy of `from` when given), selected */
export function addProfile(from?: StandardizeProfile) {
    const names = profiles().map(p => p.name);
    const base = from ? from.name : t('std.defaultName');
    const p = { ...(from ?? newProfile(base)), name: uniqueName(base, names) };
    settings.value.standardizeProfiles = [...profiles(), p];
    selectProfile(p.name);
}

/** Change the selected profile (a rename keeps it selected) */
export function updateProfile(changed: StandardizeProfile) {
    const current = selectedProfile();
    if (!current) return;
    const others = profiles().filter(p => p !== current).map(p => p.name);
    const name = changed.name.trim() ? uniqueName(changed.name.trim(), others) : current.name;
    settings.value.standardizeProfiles = profiles().map(p => (p === current ? { ...changed, name } : p));
    selectProfile(name);
}

export function deleteProfile(name: string) {
    settings.value.standardizeProfiles = profiles().filter(p => p.name !== name);
    selectProfile(profiles()[0]?.name ?? '');
}

/** The scope chosen in the dialog */
export function chosenScope(): StandardizeScope {
    const s = standardizeState.value;
    return s.scope === 'folder' ? { kind: 'folder', path: s.folder.trim() } : { kind: 'library' };
}

/** Start the selected profile (or simulate it): the dialog closes and the run goes to the background */
export function startStandardize(simulate: boolean) {
    const p = selectedProfile();
    if (!p || busyWithJob()) return;
    const request = buildRequest(p, toolProfiles(), chosenScope(), simulate);
    if (!request) return;
    send('standardizeStart', { request });
    standardizeState.value.open = false;
    notifyStartedInBackground();
}

export function stopStandardize() {
    send('standardizeStop');
}

function notify(message: string, warn = false) {
    Notify.create({
        message, position: 'top-right', timeout: warn ? 4000 : 6000,
        color: warn ? 'warning' : 'grey-9', textColor: warn ? 'black' : 'white',
    });
}

export function registerStandardizeEvents() {
    storeEvents.on('standardizeRefused', (e) => notify(t(`std.refused.${e.reason}`), true));
    storeEvents.on('standardizeDone', (e) => {
        if (e.stopped) notify(t('std.stopped'));
        else notify(t(e.simulate ? 'std.doneSimulate' : 'std.done', { through: e.through, left: e.left }));
    });
}
