<template>
<q-dialog v-model='open' @hide='onHide'>
    <q-card class='sim-dialog bg-darker text-grey-2'>
        <!-- Header -->
        <q-card-section class='sim-header row items-center justify-between q-px-md q-py-sm'>
            <div class='row items-center q-gutter-x-sm' style='min-width: 0; flex: 1;'>
                <q-btn
                    round
                    flat
                    dense
                    :color='isPlaying(trackPath || "") ? "primary" : "grey-3"'
                    :icon='isPlaying(trackPath || "") ? "mdi-pause-circle" : "mdi-play-circle"'
                    :disable='!trackPath'
                    @click='trackPath && togglePlay(trackPath)'
                >
                    <q-tooltip>{{ isPlaying(trackPath || "") ? t('common.pause') : t('common.play') }}</q-tooltip>
                </q-btn>
                <div style='min-width: 0;'>
                    <div class='text-subtitle1 text-bold text-primary ellipsis'>
                        {{ t('qt.similar.title') }}
                    </div>
                    <div class='text-caption text-grey-5 ellipsis' v-if='sourceLabel'>
                        {{ sourceLabel }}
                        <span v-if='sourceInfo?.bpm' class='q-ml-xs text-amber-4 monospace'>{{ formatBpm(sourceInfo.bpm) }} BPM</span>
                        <span v-if='sourceInfo?.key' class='q-ml-xs text-primary monospace'>{{ sourceInfo.key }}</span>
                    </div>
                </div>
            </div>
            <div class='row items-center q-gutter-x-xs'>
                <q-btn v-if='trackPath' flat round dense icon='mdi-playlist-plus' color='grey-4'>
                    <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                    <PlaylistAddMenu anchor="bottom right" self="top right" :close-depth="1" @select='(pid) => $1t.playlists.addTracks(pid, [trackPath!])' />
                </q-btn>
                <q-btn flat round dense icon='mdi-close' color='grey-5' v-close-popup />
            </div>
        </q-card-section>

        <!-- Controls bar -->
        <q-card-section class='sim-controls row items-center justify-between wrap q-gutter-sm q-px-md q-py-sm'>
            <q-btn-toggle
                v-model='mode'
                dense
                no-caps
                unelevated
                toggle-color='primary'
                toggle-text-color='black'
                color='dark'
                text-color='grey-4'
                :options='[
                    { label: t("qt.similar.modeSonic"), value: "sonic" },
                    { label: t("qt.similar.modeDj"), value: "dj" },
                ]'
                @update:model-value='fetchSimilar'
            />

            <div class='row items-center q-gutter-x-md'>
                <q-select
                    v-model='bpmTolerance'
                    dense
                    outlined
                    dark
                    emit-value
                    map-options
                    :options='bpmOptions'
                    :label='t("qt.similar.bpmRange")'
                    style='min-width: 118px;'
                    @update:model-value='fetchSimilar'
                />
                <q-toggle
                    v-model='onlyCompatibleKey'
                    dense
                    color='primary'
                    :label='t("qt.similar.compatibleKey")'
                    @update:model-value='fetchSimilar'
                />
                <q-toggle
                    v-model='sameGenreOnly'
                    dense
                    color='primary'
                    :label='t("qt.similar.sameGenre")'
                    @update:model-value='fetchSimilar'
                />
            </div>
        </q-card-section>

        <q-separator color='grey-9' />

        <!-- Body -->
        <q-card-section class='sim-body q-pa-none'>
            <div v-if='loading || analyzingSource' class='column flex-center q-pa-xl text-grey-5'>
                <q-spinner-dots color='primary' size='40px' />
                <div class='text-caption q-mt-sm'>
                    {{ analyzingSource ? t('qt.similar.analyzingTrack') : t('qt.similar.searching') }}
                </div>
            </div>

            <div v-else-if='notAnalyzedError' class='column flex-center q-pa-xl text-center'>
                <q-icon name='mdi-waveform' color='grey-6' size='48px' />
                <div class='text-subtitle2 text-grey-3 q-mt-sm'>{{ t('qt.similar.notAnalyzedTitle') }}</div>
                <div class='text-caption text-grey-5 q-mt-xs q-mb-md' style='max-width: 420px;'>
                    {{ t('qt.similar.notAnalyzedDesc') }}
                </div>
                <q-btn
                    color='primary'
                    text-color='black'
                    no-caps
                    icon='mdi-sine-wave'
                    :label='t("qt.similar.analyzeNow")'
                    @click='analyzeSourceNow'
                />
            </div>

            <div v-else-if='errorMsg' class='column flex-center q-pa-xl text-center text-red-4'>
                <q-icon name='mdi-alert-circle-outline' size='40px' />
                <div class='text-body2 q-mt-sm'>{{ errorMsg }}</div>
            </div>

            <div v-else-if='results.length === 0' class='column flex-center q-pa-xl text-center text-grey-5'>
                <q-icon name='mdi-music-note-off-outline' size='40px' />
                <div class='text-subtitle2 text-grey-3 q-mt-sm'>{{ t('qt.similar.empty') }}</div>
                <div class='text-caption text-grey-6 q-mt-xs'>
                    {{ t('qt.similar.emptyHint', { count: totalIndexed }) }}
                </div>
            </div>

            <q-list v-else separator dark class='sim-list'>
                <q-item
                    v-for='(item, idx) in results'
                    :key='item.trackId'
                    :data-sim-idx='idx'
                    class='sim-row q-px-md q-py-sm clickable'
                    :class='{ "sim-row-playing": isPlaying(item.path), "sim-row-focused": focusedIndex === idx }'
                    @click='focusedIndex = idx'
                    @dblclick='item.available && togglePlay(item.path)'
                >
                    <q-item-section avatar style='min-width: 38px;'>
                        <q-btn
                            round
                            flat
                            dense
                            :color='isPlaying(item.path) ? "primary" : "grey-4"'
                            :icon='isPlaying(item.path) ? "mdi-pause-circle" : "mdi-play-circle-outline"'
                            :disable='!item.available'
                            @click='togglePlay(item.path)'
                        />
                    </q-item-section>

                    <q-item-section style='min-width: 0;'>
                        <q-item-label class='text-body2 text-weight-medium text-grey-2 ellipsis'>
                            {{ item.title || item.filename }}
                        </q-item-label>
                        <q-item-label caption class='text-grey-5 ellipsis'>
                            <span>{{ item.artist || '-' }}</span>
                            <span v-if='item.genre' class='q-mx-xs'>·</span>
                            <span v-if='item.genre' class='text-grey-4'>{{ item.genre }}</span>
                        </q-item-label>
                    </q-item-section>

                    <q-item-section side class='sim-meta-col'>
                        <div class='row items-center no-wrap q-gutter-x-sm'>
                            <span class='monospace text-caption text-amber-4' style='width: 52px; text-align: right;'>
                                {{ item.bpm != null ? `${Math.round(item.bpm)}` : '-' }}
                            </span>
                            <span class='monospace text-caption text-primary text-bold' style='width: 34px; text-align: center;'>
                                {{ item.key || '-' }}
                            </span>
                            <div class='row items-center q-gutter-x-xs'>
                                <q-chip
                                    v-for='reason in item.matchReasons.slice(0, 2)'
                                    :key='reason'
                                    dense
                                    size='sm'
                                    color='dark'
                                    text-color='grey-4'
                                    class='q-ma-none'
                                >
                                    {{ reason }}
                                </q-chip>
                            </div>
                            <q-badge
                                :color='item.score >= 85 ? "primary" : item.score >= 70 ? "teal-6" : "grey-7"'
                                text-color='black'
                                class='monospace text-bold sim-score-badge'
                            >
                                {{ Math.round(item.score) }}%
                            </q-badge>
                            <q-btn
                                flat
                                round
                                dense
                                size='sm'
                                color='primary'
                                icon='mdi-playlist-plus'
                            >
                                <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                                <PlaylistAddMenu anchor="bottom right" self="top right" :close-depth="1" @select='(pid) => $1t.playlists.addTracks(pid, [item.path])' />
                            </q-btn>
                            <q-btn
                                v-if='$1t.editProjectId.value'
                                flat
                                round
                                dense
                                size='sm'
                                color='grey-5'
                                icon='mdi-content-cut'
                                @click='openInEdit(item.path)'
                            >
                                <q-tooltip>{{ t('qt.ctx.openEdit') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </q-item-section>
                </q-item>
            </q-list>
        </q-card-section>

        <q-separator color='grey-9' />
        <q-card-actions class='row items-center justify-between q-px-md q-py-xs text-caption text-grey-6'>
            <span>{{ t('qt.similar.indexedCount', { count: totalIndexed }) }}</span>
            <q-btn flat dense no-caps color='grey-4' :label='t("common.close")' v-close-popup />
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, nextTick, onUnmounted, ref, watch } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { events } from '../scripts/events';
import { useI18n } from '../scripts/i18n';
import { formatBpm } from '../scripts/utils';
import { playbackOpt } from '../scripts/playbackOptions';
import PlaylistAddMenu from './PlaylistAddMenu.vue';

const props = defineProps<{
    modelValue: boolean;
    trackPath: string | null;
}>();

const emit = defineEmits<{
    (e: 'update:modelValue', v: boolean): void;
}>();

const $1t = get1t();
const { t } = useI18n();
const router = useRouter();

const open = computed({
    get: () => props.modelValue,
    set: (v) => emit('update:modelValue', v),
});

const mode = ref<'sonic' | 'dj'>('dj');
const bpmTolerance = ref<number | null>(8);
const onlyCompatibleKey = ref(false);
const sameGenreOnly = ref(false);

const bpmOptions = computed(() => [
    { label: t('qt.similar.bpmAll'), value: null },
    { label: '±4 BPM', value: 4 },
    { label: '±8 BPM', value: 8 },
    { label: '±12 BPM', value: 12 },
]);

const loading = ref(false);
const analyzingSource = ref(false);
const notAnalyzedError = ref(false);
const errorMsg = ref<string | null>(null);
const sourceInfo = ref<any>(null);
const results = ref<any[]>([]);
const totalIndexed = ref(0);
const focusedIndex = ref(-1);

const sourceLabel = computed(() => {
    if (sourceInfo.value) {
        const a = sourceInfo.value.artist;
        const ti = sourceInfo.value.title || sourceInfo.value.filename;
        return a ? `${a} — ${ti}` : ti;
    }
    return props.trackPath?.split(/[\\/]/).pop() || '';
});

function isPlaying(path: string) {
    return $1t.player.value.playing && $1t.player.value.path === path;
}

function togglePlay(path: string) {
    if (isPlaying(path)) {
        $1t.player.value.pause();
    } else {
        if ($1t.player.value.path !== path) {
            $1t.player.value.loadTrack(path);
        }
        $1t.player.value.play();
    }
}

function openInEdit(path: string) {
    $1t.editPath.value = path;
    open.value = false;
    router.push('/edit');
}

// One listener per request kind: a new request replaces the previous one's
const runListeners = new Map<string, () => void>();
function listen(key: string, off: () => void) {
    runListeners.get(key)?.();
    runListeners.set(key, off);
}
function stopListener(key: string) {
    runListeners.get(key)?.();
    runListeners.delete(key);
}

function fetchSimilar() {
    if (!props.trackPath) return;
    loading.value = true;
    notAnalyzedError.value = false;
    errorMsg.value = null;

    listen('similarity', events.on('similarityResults', (json) => {
        loading.value = false;
        if (json.ok && json.data) {
            sourceInfo.value = json.data.source;
            results.value = json.data.results || [];
            totalIndexed.value = json.data.totalIndexed || 0;
        } else {
            const err = String(json.error || 'Error');
            if (err.toLowerCase().includes('not analyzed') || err.toLowerCase().includes('embedding not found')) {
                notAnalyzedError.value = true;
            } else {
                errorMsg.value = err;
            }
        }
    }));

    $1t.send('similarityFind', {
        query: {
            path: props.trackPath,
            mode: mode.value,
            limit: 30,
            bpmTolerance: bpmTolerance.value,
            onlyCompatibleKey: onlyCompatibleKey.value,
            sameGenreOnly: sameGenreOnly.value,
        },
    });
}

function analyzeSourceNow() {
    if (!props.trackPath || analyzingSource.value) return;
    analyzingSource.value = true;
    notAnalyzedError.value = false;

    listen('analyzer', events.on('analyzerDone', () => {
        stopListener('analyzer');
        analyzingSource.value = false;
        fetchSimilar();
    }));

    $1t.send('analyzerStart', {
        config: {
            ...$1t.settings.value.analyzer,
            analyzeBpm: true,
            analyzeKey: true,
            analyzeSimilarity: true,
            dryRun: true,
        },
        files: [props.trackPath],
    });
}

function loadTrackWithAutoplayState(path: string) {
    if (playbackOpt($1t.settings.value, 'continuePlayback') && $1t.player.value.playing) {
        if ($1t.player.value.path !== path) {
            $1t.player.value.loadTrack(path);
        }
        $1t.player.value.play();
    } else {
        $1t.player.value.loadTrack(path);
    }
}

function scrollFocusedIntoView(idx: number) {
    nextTick(() => {
        const el = document.querySelector(`[data-sim-idx="${idx}"]`) as HTMLElement | null;
        el?.scrollIntoView({ block: 'nearest' });
    });
}

function onSimilarKeyDown(ev: KeyboardEvent) {
    if (!open.value) return;
    const active = document.activeElement as HTMLElement | null;
    const tag = active?.tagName?.toUpperCase() || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA' || active?.isContentEditable) return;

    const code = ev.code;
    const key = ev.key;
    const mod = ev.ctrlKey || ev.metaKey;
    const plain = !mod && !ev.altKey;
    const step = (ev.altKey || mod) ? 10 : 1;
    const list = results.value;

    if (key === 'ArrowLeft' || (code === 'KeyH' && plain)) {
        ev.preventDefault();
        ev.stopPropagation();
        $1t.player.value.seek(Math.max(0, ($1t.player.value.position || 0) - 10000));
        return;
    }
    if (key === 'ArrowRight' || (code === 'KeyL' && plain)) {
        ev.preventDefault();
        ev.stopPropagation();
        const dur = $1t.player.value.duration || 0;
        $1t.player.value.seek(Math.min(dur > 0 ? dur : Infinity, ($1t.player.value.position || 0) + 30000));
        return;
    }
    if (code === 'Space') {
        ev.preventDefault();
        ev.stopPropagation();
        const cur = list[focusedIndex.value];
        if ($1t.player.value.path) {
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
        } else if (cur?.available) {
            togglePlay(cur.path);
        }
        return;
    }
    if (list.length === 0) return;
    const baseIdx = focusedIndex.value >= 0
        ? focusedIndex.value
        : list.findIndex(t => t.path === $1t.player.value.path);
    const isJ = code === 'KeyJ' || key === 'j' || key === 'J' || key === '∆' || (ev as any).keyCode === 74;
    const isK = code === 'KeyK' || key === 'k' || key === 'K' || key === '˚' || (ev as any).keyCode === 75;
    if (key === 'ArrowDown' || code === 'ArrowDown' || isJ) {
        ev.preventDefault();
        ev.stopPropagation();
        const next = Math.min(list.length - 1, Math.max(0, baseIdx + step));
        focusedIndex.value = next;
        scrollFocusedIntoView(next);
        const tr = list[next];
        if (tr?.available) loadTrackWithAutoplayState(tr.path);
    } else if (key === 'ArrowUp' || code === 'ArrowUp' || isK) {
        ev.preventDefault();
        ev.stopPropagation();
        const prev = Math.max(0, (baseIdx < 0 ? 0 : baseIdx) - step);
        focusedIndex.value = prev;
        scrollFocusedIntoView(prev);
        const tr = list[prev];
        if (tr?.available) loadTrackWithAutoplayState(tr.path);
    } else if (key === 'Enter') {
        const cur = list[focusedIndex.value];
        if (cur?.available) {
            ev.preventDefault();
            ev.stopPropagation();
            togglePlay(cur.path);
        }
    }
}

let prevTrackEnded: (() => boolean) | null = null;
let modalActive = false;

function attachModalHandlers() {
    if (modalActive) return;
    modalActive = true;
    prevTrackEnded = $1t.onPlayerTrackEnded;
    $1t.onPlayerTrackEnded = () => {
        if (!open.value || !playbackOpt($1t.settings.value, 'autoPlayNext')) return false;
        const list = results.value;
        if (list.length === 0) return false;
        const curIdx = list.findIndex(tr => tr.path === $1t.player.value.path);
        const start = curIdx >= 0 ? curIdx + 1 : 0;
        for (let i = start; i < list.length; i++) {
            const next = list[i];
            if (next.available) {
                focusedIndex.value = i;
                scrollFocusedIntoView(i);
                $1t.player.value.loadTrack(next.path);
                $1t.player.value.play();
                return true;
            }
        }
        return false;
    };
    window.addEventListener('keydown', onSimilarKeyDown, true);
}

function detachModalHandlers() {
    if (!modalActive) return;
    modalActive = false;
    $1t.onPlayerTrackEnded = prevTrackEnded;
    prevTrackEnded = null;
    window.removeEventListener('keydown', onSimilarKeyDown, true);
}

function onHide() {
    stopListener('similarity');
    detachModalHandlers();
}

watch(
    () => [props.modelValue, props.trackPath],
    ([visible, path]) => {
        if (visible) {
            attachModalHandlers();
            if (path) {
                focusedIndex.value = -1;
                fetchSimilar();
            }
        } else {
            detachModalHandlers();
        }
    },
    { immediate: true }
);

onUnmounted(() => {
    runListeners.forEach((off) => off());
    runListeners.clear();
    detachModalHandlers();
});
</script>

<style lang='scss' scoped>
.sim-dialog {
    width: 820px;
    max-width: 94vw;
    max-height: 84vh;
    display: flex;
    flex-direction: column;
    border: 1px solid rgba(255, 255, 255, 0.1);
}
.sim-header {
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.sim-controls {
    background: rgba(255, 255, 255, 0.02);
}
.sim-body {
    flex: 1 1 auto;
    min-height: 220px;
    max-height: 56vh;
    overflow-y: auto;
}
.sim-row {
    transition: background 0.12s ease;
    &:hover {
        background: rgba(255, 255, 255, 0.04);
    }
}
.sim-row-playing {
    background: rgba(0, 210, 191, 0.08);
}
.sim-row-focused {
    background: rgba(0, 210, 191, 0.14);
    box-shadow: inset 2px 0 0 #00d2bf;
}
.sim-score-badge {
    min-width: 44px;
    justify-content: center;
    padding: 4px 6px;
}
</style>
