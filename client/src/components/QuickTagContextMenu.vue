<template>
    <q-menu touch-position context-menu class='no-menu-shadow'>
        <q-list>

            <!-- Play / Pause -->
            <q-item dense :clickable='!isMulti' :disable='isMulti' v-close-popup @click='!isMulti && togglePlay()'>
                <q-item-section avatar>
                    <q-icon :name='isPlaying ? "mdi-pause" : "mdi-play"'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ isPlaying ? t('player.pause') : t('player.play') }}
                </q-item-section>
            </q-item>

            <!-- Edit tags -->
            <q-item dense :clickable='!isMulti' :disable='isMulti' v-close-popup @click='!isMulti && emit("edit-tags")'>
                <q-item-section avatar>
                    <q-icon name='mdi-pencil'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.editTags') }}
                </q-item-section>
            </q-item>

            <!-- Tools submenu -->
            <q-item dense clickable>
                <q-item-section avatar>
                    <q-icon name='mdi-layers-triple-outline'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.batchActions') }}
                </q-item-section>
                <q-item-section side>
                    <q-icon name='mdi-chevron-right' size='xs' />
                </q-item-section>

                <q-menu anchor='top end' self='top start' class='no-menu-shadow'>
                    <q-list>
                        <q-item dense clickable v-close-popup='2' @click='emit("manual-tag")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-tag-multiple'></q-icon>
                            </q-item-section>
                            <q-item-section>Auto Tag</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("auto-rename")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-file-edit-outline'></q-icon>
                            </q-item-section>
                            <q-item-section>Auto Rename</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("loudness")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-volume-high'></q-icon>
                            </q-item-section>
                            <q-item-section>Loudness</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("convert")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-swap-horizontal'></q-icon>
                            </q-item-section>
                            <q-item-section>{{ t('nav.converter') }}</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("analyzer")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-sine-wave'></q-icon>
                            </q-item-section>
                            <q-item-section>{{ t('nav.analyzer') }}</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("repair")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-wrench-check'></q-icon>
                            </q-item-section>
                            <q-item-section>{{ t('nav.repair') }}</q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </q-item>

            <!-- View spectrogram -->
            <q-item dense :clickable='!isMulti' :disable='isMulti' v-close-popup @click='!isMulti && emit("spectrogram")'>
                <q-item-section avatar>
                    <q-icon name='mdi-waveform'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.spectrogram') }}
                </q-item-section>
            </q-item>

            <!-- Open in Edit -->
            <q-item dense :clickable='!isMulti && !!$1t.editProjectId.value' :disable='isMulti || !$1t.editProjectId.value' v-close-popup @click='!isMulti && $1t.editProjectId.value && openInEdit()'>
                <q-item-section avatar>
                    <q-icon name='mdi-content-cut'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.openEdit') }}
                </q-item-section>
            </q-item>

            <q-separator />

            <!-- Add to Playlist submenu -->
            <q-item dense clickable>
                <q-item-section avatar>
                    <q-icon name='mdi-playlist-plus'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('playlists.addToPlaylist') }}
                </q-item-section>
                <q-item-section side>
                    <q-icon name='mdi-chevron-right' size='xs' />
                </q-item-section>
                <PlaylistAddMenu menu-class="no-menu-shadow" @select="(pid) => $1t.playlists.addTracks(pid, targetPaths)" />
            </q-item>

            <q-separator />

            <!-- Show similar tracks -->
            <q-item dense :clickable='!isMulti' :disable='isMulti' v-close-popup @click='!isMulti && emit("similar")'>
                <q-item-section avatar>
                    <q-icon name='mdi-creation' color='primary'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.showSimilar') }}
                </q-item-section>
            </q-item>

            <!-- Send to Discovery -->
            <q-item dense clickable v-close-popup @click='sendToDiscoverySeeds'>
                <q-item-section avatar>
                    <q-icon name='mdi-compass-outline' color='primary'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('discovery.sendToDiscovery') }}<span v-if='isMulti'> ({{ targetPaths.length }})</span>
                </q-item-section>
            </q-item>
            <q-item v-if='!isMulti' dense clickable v-close-popup @click='sendToDiscoveryJourney("start")'>
                <q-item-section avatar>
                    <q-icon name='mdi-map-marker-path' color='teal-3'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('discovery.sendJourneyStart') }}
                </q-item-section>
            </q-item>
            <q-item v-if='!isMulti' dense clickable v-close-popup @click='sendToDiscoveryJourney("end")'>
                <q-item-section avatar>
                    <q-icon name='mdi-flag-checkered' color='amber-5'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('discovery.sendJourneyEnd') }}
                </q-item-section>
            </q-item>

            <q-separator />

            <!-- Open file location -->
            <q-item dense :clickable='!isMulti' :disable='isMulti' v-close-popup @click='!isMulti && openLocation()'>
                <q-item-section avatar>
                    <q-icon name='mdi-folder-open-outline'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.reveal') }}
                </q-item-section>
            </q-item>

        </q-list>
    </q-menu>
</template>

<script lang='ts' setup>
import { computed, toRefs } from 'vue';
import { useRouter } from 'vue-router';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { addTracksToDiscoverySeeds, DiscoveryTrackSummary, setDiscoveryJourneyTrack } from '../scripts/discovery';
import { explorerState } from '../scripts/explorer';
import PlaylistAddMenu from './PlaylistAddMenu.vue';

const emit = defineEmits(['manual-tag', 'auto-rename', 'loudness', 'convert', 'analyzer', 'repair', 'edit-tags', 'spectrogram', 'similar']);
const props = defineProps({
    path: { type: String, required: true }
});
const { path } = toRefs(props);
const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const router = useRouter();

const targetPaths = computed(() => {
    const sel = $1t.quickTag.value.track.tracks.map(tr => tr.path);
    if (sel.length > 1 && sel.includes(path.value)) return sel;
    return [path.value];
});
const isMulti = computed(() => targetPaths.value.length > 1);
const isPlaying = computed(() => $1t.player.value.playing && $1t.player.value.path === path.value);

function togglePlay() {
    const tr = $1t.quickTag.value.tracks.find(x => x.path === path.value);
    if (tr && ($1t.quickTag.value.track.tracks.length !== 1 || $1t.quickTag.value.track.tracks[0].path !== path.value)) {
        $1t.loadQTTrack(tr);
    }
    if (isPlaying.value) {
        $1t.player.value.pause();
    } else {
        if ($1t.player.value.path !== path.value) {
            $1t.player.value.loadTrack(path.value);
        }
        $1t.player.value.play();
    }
}

function openInEdit() {
    $1t.editPath.value = path.value;
    router.push('/edit');
}

function openLocation() {
    const paneId = explorerState.value.activePaneId || 'left';
    $1t.explorer.revealFileInTab(paneId, path.value);
    router.push('/explorer');
}

function buildQtSummary(p: string): DiscoveryTrackSummary {
    const tr = $1t.quickTag.value.tracks.find(x => x.path === p);
    const filename = p.split(/[\\/]/).pop() || p;
    return {
        trackId: p,
        path: p,
        filename,
        artist: tr?.artists?.join(', ') || '',
        title: tr?.title || filename,
        genre: tr?.genres?.[0] || '',
        bpm: tr?.bpm ?? null,
        key: tr?.key ?? null,
        energy: null,
        durationSec: 0,
    };
}

function sendToDiscoverySeeds() {
    const list = targetPaths.value.map(buildQtSummary);
    addTracksToDiscoverySeeds(list, 'pos');
    $q.notify({ message: `${t('discovery.sendToDiscovery')} (${list.length})`, color: 'primary', textColor: 'black', timeout: 1800, position: 'top-right' });
}

function sendToDiscoveryJourney(which: 'start' | 'end') {
    const tr = buildQtSummary(path.value);
    setDiscoveryJourneyTrack(tr, which);
    $q.notify({ message: which === 'start' ? t('discovery.sendJourneyStart') : t('discovery.sendJourneyEnd'), color: 'primary', textColor: 'black', timeout: 1800, position: 'top-right' });
}

</script>

<style lang='scss'>
.no-menu-shadow {
    box-shadow: none !important;
    outline: solid 1px #ffffff69;
}
</style>