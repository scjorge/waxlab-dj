// Auto tagger: its config, the platforms, and the tagging run (6.1)
import { Dialog, type DialogChainObject } from 'quasar';
import { ref, type Ref } from 'vue';
import { AutotaggerConfig, TaggerStatus, type ConfigCallbackResponse } from '../scripts/autotagger';
import type { Playlist } from '../scripts/utils';
import { libraryState, loadLibraryDashboard, loadLibraryTracks } from '../scripts/library';
import { playlistState } from '../scripts/playlists';
import PlatformsRepoVue from '../components/PlatformsRepo.vue';
import { t, translateError } from '../scripts/i18n';
import { send, storeEvents } from './connection';
import { info, onError } from './app';
import { settings } from './settings';
import { playlists } from './files';

export const config: Ref<AutotaggerConfig> = ref(new AutotaggerConfig());
export const taggerStatus: Ref<TaggerStatus> = ref(new TaggerStatus());
export const autoTaggerPlaylist: Ref<Playlist> = ref({});

let loadingPlatformsDialog: DialogChainObject | undefined;

/** Ask the backend for the platforms, with a progress dialog until they arrive */
export function loadPlatforms() {
    send('loadPlatforms');
    loadingPlatformsDialog = Dialog.create({
        title: t('at.loadingPlatforms'),
        progress: {
            color: 'primary'
        },
        persistent: true,
        ok: false,
        cancel: false,
    });
}

export function hidePlatformsDialog() {
    loadingPlatformsDialog?.hide();
    loadingPlatformsDialog = undefined;
}

/** Use a saved auto tagger profile */
export function loadATProfile(name: string) {
    const profile = settings.value.autoTaggerProfiles.find(p => p.name == name);
    if (profile == null) throw Error('Invalid profile');

    config.value.loadSettings(profile.config);
    settings.value.autoTaggerProfile = name;
    // Update custom values in case
    send('defaultCustomPlatformSettings');
}

export function stopTagging() {
    send('stopTagging');
}

export function registerAutotaggerEvents() {
    storeEvents.on('defaultCustomPlatformSettings', (json) => {
        const custom = config.value.custom;
        // Update custom platform settings to V2
        if (!custom['beatport'] || typeof custom['beatport']['art_resolution'] === 'object') {
            config.value.custom = json.custom;
        }
        // Merge platform custom
        for (const platform of Object.keys(json.custom)) {
            // All keys
            if (!config.value.custom[platform]) {
                config.value.custom[platform] = json.custom[platform];
                continue;
            }
            // Per key
            for (const key of Object.keys(json.custom[platform])) {
                if (!config.value.custom[platform][key]) {
                    config.value.custom[platform][key] = json.custom[platform][key];
                }
            }
        }
    });
    storeEvents.on('startTagging', (json) => {
        taggerStatus.value.reset();
        taggerStatus.value.running = true;
        taggerStatus.value.total = json.files;
        taggerStatus.value.type = json.type;
    });
    storeEvents.on('taggingProgress', (json) => {
        taggerStatus.value.progress = json.status.progress;
        // De duplicate failed
        const i = taggerStatus.value.statuses.findIndex((s) => s[0].status.path == json.status.status.path);
        if (i != -1) {
            taggerStatus.value.statuses[i].push(json.status);
        } else {
            taggerStatus.value.statuses.unshift([json.status]);
        }
    });
    storeEvents.on('taggingDone', (json) => {
        taggerStatus.value.running = false;
        taggerStatus.value.done = true;
        taggerStatus.value.progress = 1.0;
        taggerStatus.value.data = json.data;
        if (libraryState.tracks.length > 0) {
            loadLibraryTracks();
        }
        if (libraryState.dashboard) {
            loadLibraryDashboard();
        }
        if (playlistState.value.selectedNodeId) {
            playlists.selectNode(playlistState.value.selectedNodeId);
        }
    });
    storeEvents.on('configCallback', (json) => {
        const response = json.response as ConfigCallbackResponse;
        switch (response.type) {
            case 'empty':
                break;
            case 'error':
                onError(response.error);
                break;
            case 'updateConfig':
                if (['__proto__', 'constructor', 'prototype'].includes(json.platform)) {
                    console.error(`Invalid platform key: ${json.platform}`);
                    break;
                }
                Object.assign(config.value.custom[json.platform], response.config);
                break;
        }
    });
    storeEvents.on('loadPlatforms', (json) => {
        info.value.platforms = json.platforms;
        send('defaultCustomPlatformSettings');
        hidePlatformsDialog();
    });
    storeEvents.on('repoManifest', (json) => {
        Dialog.create({
            component: PlatformsRepoVue,
            componentProps: {
                manifest: json.manifest
            }
        });
    });
    storeEvents.on('installPlatform', (json) => {
        const isOk = json.status == 'ok';
        Dialog.create({
            title: isOk ? t('at.platformInstalledTitle') : t('at.platformInstallFailedTitle'),
            message: isOk ? t('at.platformInstalledMsg') : translateError(json.error),
            persistent: true,
            cancel: false,
            ok: {
                color: 'primary'
            }
        })
        .onOk(() => {
            window.location.reload();
        });
    });
}
