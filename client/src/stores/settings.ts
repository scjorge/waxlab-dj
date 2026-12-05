// The user's settings: loaded from and saved to the backend (6.1)
import { Notify, setCssVar } from 'quasar';
import { ref, type Ref } from 'vue';
import { Settings } from '../scripts/settings';
import { t } from '../scripts/i18n';
import { send, storeEvents } from './connection';
import { info, spotify } from './app';
import { config } from './autotagger';
import { player } from './player';

export const settings: Ref<Settings> = ref(new Settings());

/** Save the settings to the backend */
export function saveSettings(notif = true) {
    settings.value.saveATProfile(settings.value.autoTaggerProfile, config.value);
    // Very dirty way to clone a dict, but eh
    settings.value.autoTaggerConfig = JSON.parse(JSON.stringify(config.value));
    settings.value.volume = player.value.volume;
    send('saveSettings', { settings: JSON.parse(JSON.stringify(settings.value)) });
    if (notif)
        Notify.create({
            message: t('settings.saved'),
            color: 'primary',
            textColor: 'black',
            timeout: 500,
            position: 'top-right'
        });
}

/** Apply settings read from the backend */
export function loadSettings(data: any) {
    settings.value = Settings.fromJson(data);

    // AT config (nested)
    config.value.loadSettings(settings.value.autoTaggerConfig);

    // Restore specific
    player.value.volume = settings.value.volume ?? 0.5;
    player.value.audio.volume = player.value.volume;
    player.value.setVolume(player.value.volume);
    setCssVar('primary', settings.value.primaryColor ?? '#00D2BF');
    spotify.value.clientId = settings.value.audioFeatures.spotifyClientId;
    spotify.value.clientSecret = settings.value.audioFeatures.spotifyClientSecret;

    // Migrate to enable subgenres
    for (let i = 0; i < settings.value.quickTag.genres.length; i++) {
        if (!settings.value.quickTag.genres[i].subgenres) {
            settings.value.quickTag.genres[i]['subgenres'] = [];
        }
    }
}

export function registerSettingsEvents() {
    storeEvents.on('loadSettings', (json) => {
        loadSettings(json.settings);
        const s = settings.value;
        if (!Array.isArray(s.libraryRoots)) {
            s.libraryRoots = [];
        }
        if (!Array.isArray(s.libraryExcluded)) {
            s.libraryExcluded = [];
        }
        if (!s.libraryRootsInitialized) {
            if (s.libraryRoots.length === 0 && s.path?.trim()) {
                s.libraryRoots = [s.path.trim()];
            }
            s.libraryRootsInitialized = true;
        }
        send('librarySyncConfig', {
            roots: s.libraryRoots,
            excluded: s.libraryExcluded,
        });
        if (!s.streamDownloadDir?.trim() && info.value.systemDirs?.defaultStreamDir) {
            s.streamDownloadDir = info.value.systemDirs.defaultStreamDir;
        }
        if (!s.editsExportDir?.trim() && info.value.systemDirs?.defaultEditsDir) {
            s.editsExportDir = info.value.systemDirs.defaultEditsDir;
        }
    });
}
