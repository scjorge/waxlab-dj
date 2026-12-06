<template>
<WlDialog
    :model-value="modelValue" size="xl" icon="mdi-music-box-multiple-outline" :title="title"
    @update:model-value="emit('update:modelValue', $event)"
>
    <template #header-extra>
        <q-btn
            v-if="$1t.player.value.path"
            outline dense no-caps size="sm" color="primary" icon="mdi-play-box-outline"
            :label="t('discovery.useCurrentPlayer')"
            @click="usePlayerTrack"
        />
    </template>

    <q-input
        v-model="query"
        dense
        outlined
        dark
        clearable
        autofocus
        :placeholder="t('discovery.searchTrack')"
        @update:model-value="onInput"
        @keydown.esc.stop.prevent="emit('update:modelValue', false)"
    >
        <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
    </q-input>

    <q-scroll-area class="picker-list">
        <div v-if="loading" class="row flex-center q-pa-xl">
            <q-circular-progress indeterminate color="primary" size="34px" />
        </div>
        <div v-else-if="tracks.length === 0" class="text-caption text-grey-5 q-pa-xl text-center">
            {{ t('discovery.pickerEmpty') }}
        </div>
        <div v-else class="picker-rows q-px-sm q-pb-sm">
            <div
                v-for="tr in tracks"
                :key="tr.trackId"
                class="picker-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                :class="{ 'picker-row-playing': $1t.player.value.path === tr.path }"
                @click="onRowClick(tr)"
            >
                <q-checkbox
                    v-if="mode === 'seeds'"
                    v-model="selectedIds"
                    :val="tr.trackId"
                    dense dark color="primary" class="q-mr-xs"
                    @click.stop
                />
                <q-btn
                    flat round dense size="sm"
                    :icon="$1t.player.value.path === tr.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                    :color="$1t.player.value.path === tr.path ? 'primary' : 'grey-4'"
                    @click.stop="togglePreview(tr.path)"
                />
                <div class="col q-mx-sm picker-text">
                    <div class="text-body2 text-grey-2 ellipsis">{{ tr.title || tr.filename }}</div>
                    <div class="text-caption text-grey-5 ellipsis">
                        {{ tr.artist || '—' }} <span v-if="tr.genre">• {{ tr.genre }}</span>
                    </div>
                </div>
                <div class="text-right monospace q-mr-md picker-meta">
                    <div class="text-caption text-amber-4">{{ tr.bpm ? Math.round(tr.bpm) : '—' }} BPM</div>
                    <div class="text-caption text-pink-4">{{ tr.key || '—' }}</div>
                </div>
                <div class="row no-wrap picker-actions" @click.stop>
                    <template v-if="mode === 'seeds'">
                        <q-btn flat dense size="sm" color="positive" icon="mdi-plus-circle-outline" @click="emit('pickSeed', tr, 'pos')">
                            <q-tooltip>{{ t('discovery.addPos') }}</q-tooltip>
                        </q-btn>
                        <q-btn flat dense size="sm" color="negative" icon="mdi-minus-circle-outline" @click="emit('pickSeed', tr, 'neg')">
                            <q-tooltip>{{ t('discovery.addNeg') }}</q-tooltip>
                        </q-btn>
                    </template>
                    <template v-else-if="mode === 'journey'">
                        <q-btn outline dense size="sm" color="primary" label="A" class="q-px-sm picker-ab" @click="emit('pickJourney', tr, 'start'); close();" />
                        <q-btn outline dense size="sm" color="amber-5" label="B" class="q-px-sm picker-ab" @click="emit('pickJourney', tr, 'end'); close();" />
                    </template>
                    <template v-else>
                        <q-btn outline dense no-caps size="sm" color="primary" :label="t('discovery.useAsRef')" @click="emit('pickGalaxy', tr); close();" />
                    </template>
                </div>
            </div>
        </div>
    </q-scroll-area>

    <template #actions>
        <div class="text-caption text-grey-5">
            <span v-if="mode === 'seeds' && selectedIds.length > 0">{{ t('disc.selectedCount', { n: selectedIds.length }) }}</span>
        </div>
        <q-space />
        <q-btn flat no-caps color="grey-4" :label="t('common.close')" v-close-popup />
        <q-btn
            v-if="mode === 'seeds' && selectedIds.length > 0"
            unelevated no-caps color="primary" text-color="black" icon="mdi-plus"
            :label="`${t('discovery.addSelectedSeeds')} (${selectedIds.length})`"
            @click="addSelectedSeeds"
        />
    </template>
</WlDialog>
</template>

<script lang="ts" setup>
import { computed, onUnmounted, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { DiscoveryTrackSummary, setDiscoveryPickerSearchHandler } from '../scripts/discovery';
import { WlDialog } from './ui';

const props = defineProps<{
    modelValue: boolean;
    mode: 'seeds' | 'journey' | 'galaxy';
}>();

const emit = defineEmits<{
    (e: 'update:modelValue', v: boolean): void;
    (e: 'pickSeed', track: DiscoveryTrackSummary, kind: 'pos' | 'neg'): void;
    (e: 'pickSeedsBatch', tracks: DiscoveryTrackSummary[]): void;
    (e: 'pickJourney', track: DiscoveryTrackSummary, which: 'start' | 'end'): void;
    (e: 'pickGalaxy', track: DiscoveryTrackSummary): void;
    (e: 'usePlayer'): void;
}>();

const $1t = get1t();
const { t } = useI18n();

const query = ref('');
const loading = ref(false);
const tracks = ref<DiscoveryTrackSummary[]>([]);
const selectedIds = ref<string[]>([]);
let timer: any = null;

const title = computed(() => {
    if (props.mode === 'journey') return t('discovery.pickJourneyTitle');
    if (props.mode === 'galaxy') return t('discovery.pickGalaxyTitle');
    return t('discovery.pickSeedsTitle');
});

function close() {
    emit('update:modelValue', false);
}

function runSearch(q: string) {
    loading.value = true;
    setDiscoveryPickerSearchHandler((data) => {
        loading.value = false;
        tracks.value = data;
    });
    $1t.send('discoveryTrackSearch', { query: q, limit: 60 });
}

function onInput(val: string | number | null) {
    clearTimeout(timer);
    const q = String(val || '').trim();
    timer = setTimeout(() => runSearch(q), 160);
}

function togglePreview(path: string) {
    if ($1t.player.value.path === path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
        return;
    }
    $1t.player.value.wasPlaying = true;
    $1t.player.value.loadTrack(path);
    setTimeout(() => {
        if ($1t.player.value.path === path && !$1t.player.value.playing) {
            $1t.player.value.play();
        }
    }, 120);
}

function onRowClick(tr: DiscoveryTrackSummary) {
    if (props.mode === 'seeds') {
        const idx = selectedIds.value.indexOf(tr.trackId);
        if (idx >= 0) selectedIds.value.splice(idx, 1);
        else selectedIds.value.push(tr.trackId);
    } else if (props.mode === 'galaxy') {
        emit('pickGalaxy', tr);
        close();
    }
}

function addSelectedSeeds() {
    const idSet = new Set(selectedIds.value);
    const picked = tracks.value.filter(tr => idSet.has(tr.trackId));
    if (picked.length > 0) emit('pickSeedsBatch', picked);
    selectedIds.value = [];
    close();
}

function usePlayerTrack() {
    emit('usePlayer');
    close();
}

watch(() => props.modelValue, (open) => {
    if (open) {
        selectedIds.value = [];
        runSearch(query.value.trim());
    } else {
        clearTimeout(timer);
        loading.value = false;
        setDiscoveryPickerSearchHandler(null);
    }
});

onUnmounted(() => {
    clearTimeout(timer);
    setDiscoveryPickerSearchHandler(null);
});
</script>

<style scoped>
/* A fixed list height, so the dialog doesn't jump while the search results change */
.picker-list { height: 380px; }
.picker-rows { display: flex; flex-direction: column; gap: var(--space-2); }
.picker-text { min-width: 0; }
/* BPM and key column: fits "128 BPM" so the rows line up */
.picker-meta { width: 84px; }
.picker-actions { gap: var(--space-3); }
/* The A / B buttons are square, as wide as they are tall */
.picker-ab { min-width: var(--control-h); }
.picker-row {
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(255, 255, 255, 0.05);
}
.picker-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.picker-row-playing {
    background: rgba(0, 210, 191, 0.12);
    border-color: rgba(0, 210, 191, 0.4);
}
</style>
