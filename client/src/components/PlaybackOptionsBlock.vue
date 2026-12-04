<template>
    <div class='row items-center no-wrap dj-pill-group' style='gap: var(--space-1);'>
        <q-btn
            v-if='autosave'
            flat dense round size='sm'
            icon='mdi-content-save-check-outline'
            :color='$1t.settings.value.quickTag.autosave ? "primary" : "grey-6"'
            @click='toggleAutosave'
        >
            <q-tooltip>{{ t('settings.gen.autosave') }}</q-tooltip>
        </q-btn>
        <q-btn
            flat dense round size='sm'
            icon='mdi-play-circle-outline'
            :color='val("continuePlayback") ? "primary" : "grey-6"'
            @click='toggle("continuePlayback")'
        >
            <q-tooltip>{{ t('settings.gen.continuePlayback') }}</q-tooltip>
        </q-btn>
        <q-btn
            flat dense round size='sm'
            icon='mdi-cursor-default-click-outline'
            :color='val("playOnSeek") ? "primary" : "grey-6"'
            @click='toggle("playOnSeek")'
        >
            <q-tooltip>{{ t('settings.gen.playOnSeek') }}</q-tooltip>
        </q-btn>
        <q-btn
            flat dense round size='sm'
            icon='mdi-skip-next-circle-outline'
            :color='val("autoPlayNext") ? "primary" : "grey-6"'
            @click='toggle("autoPlayNext")'
        >
            <q-tooltip>{{ t('settings.gen.autoPlayNext') }}</q-tooltip>
        </q-btn>
    </div>
</template>

<script lang='ts' setup>
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { playlistPlaybackOpts, savePlaylistPlaybackOpts, PlaybackKey } from '../scripts/playbackOptions';

const props = defineProps<{ autosave?: boolean; scope?: 'library' | 'playlist' }>();

const $1t = get1t();
const { t } = useI18n();

function val(key: PlaybackKey): boolean {
    return props.scope === 'playlist' ? playlistPlaybackOpts[key] : $1t.settings.value[key];
}

function toggle(key: PlaybackKey) {
    if (props.scope === 'playlist') {
        playlistPlaybackOpts[key] = !playlistPlaybackOpts[key];
        savePlaylistPlaybackOpts();
        return;
    }
    $1t.settings.value[key] = !$1t.settings.value[key];
    $1t.saveSettings(false);
}

function toggleAutosave() {
    $1t.settings.value.quickTag.autosave = !$1t.settings.value.quickTag.autosave;
    $1t.saveSettings(false);
}
</script>
