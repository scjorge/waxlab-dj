<!-- Collection › Tracks (redesign phase 5): the library in WlTrackTable, a search, and the selected
     track in WlInspector. The parent filters and sorts the rows (the keyboard moves through the
     same list). -->
<template>
<div class='lib-tracks'>
    <div class='lib-tracks__main'>
        <div class='lib-tracks__toolbar'>
            <q-input
                v-model='search'
                dense outlined dark clearable
                class='lib-tracks__search'
                :placeholder='t("library.searchTracks")'
                data-test='library-track-search'
            >
                <template #prepend><WlIcon name='mdi-magnify' size='sm' /></template>
            </q-input>
            <span class='lib-tracks__count wl-num'>{{ rows.length }} {{ t('library.tracksCount') }}</span>
        </div>
        <WlTrackTable
            v-if='rows.length'
            ref='table'
            class='lib-tracks__table'
            :rows='rows'
            :sort='sort'
            :selected-id='selected?.trackId ?? null'
            :playing-path='playingPath'
            :playing='playing'
            @update:sort='emit("update:sort", $event)'
            @select='(_row, i) => emit("update:selectedIndex", i)'
            @play='row => emit("play", row.path)'
        />
        <WlEmptyState v-else icon='mdi-music-note-off-outline' :title='t("library.noTracksFound")' />
    </div>
    <WlInspector
        v-model:open='inspectorOpen'
        :title='selected ? (selected.title || selected.filename) : ""'
        :subtitle='selected?.artist'
    >
        <template v-if='selected'>
            <div class='lib-tracks__readouts'>
                <WlStat :label='t("tracks.colBpm")' :value='selected.bpm ? Math.round(selected.bpm) : "—"' />
                <div class='lib-tracks__readout'>
                    <span class='lib-tracks__label'>{{ t('tracks.colKey') }}</span>
                    <WlKeyBadge :value='selected.key ?? ""' />
                </div>
                <div class='lib-tracks__readout'>
                    <span class='lib-tracks__label'>{{ t('tracks.colEnergy') }}</span>
                    <WlEnergyMeter :value='selected.energy === null ? null : selected.energy * 10' />
                </div>
            </div>
            <WlMiniWave class='lib-tracks__wave' :peaks='trackWaves.get(selected.trackId) ?? null' />
            <WlSection :title='t("library.insp.track")'>
                <dl class='lib-tracks__facts'>
                    <template v-for='f in facts' :key='f.label'>
                        <dt>{{ f.label }}</dt>
                        <dd class='ellipsis'>{{ f.value }}</dd>
                    </template>
                </dl>
            </WlSection>
            <WlSection :title='t("library.insp.file")'>
                <WlPathText :value='selected.path' keep='end' />
            </WlSection>
        </template>
        <template #empty>
            <div class='lib-tracks__hint'>{{ t('library.selectTrack') }}</div>
        </template>
        <template #actions>
            <q-btn unelevated no-caps color='primary' text-color='black' icon='mdi-play' :label='t("library.insp.play")' :disable='selected?.available === false' @click='selected && emit("play", selected.path)' />
            <q-btn outline no-caps color='primary' icon='mdi-tag-multiple' :label='t("library.insp.openTag")' @click='selected && emit("openTag", selected.path)' />
            <q-btn flat no-caps color='wl-1' icon='mdi-folder-open-outline' :label='t("library.insp.reveal")' @click='selected && emit("reveal", selected.path)' />
        </template>
    </WlInspector>
</div>
</template>

<script lang='ts' setup>
import { computed, ref, watch } from 'vue';
import { useI18n } from '../../scripts/i18n';
import type { LibraryTrackItem } from '../../scripts/library';
import { requestTrackWaves, trackWaves } from '../../stores/trackWaves';
import { WlEmptyState, WlEnergyMeter, WlIcon, WlInspector, WlKeyBadge, WlMiniWave, WlPathText, WlSection, WlStat, WlTrackTable } from '../ui';
import type { TrackSort } from '../ui/WlTrackTable.vue';
import type { TrackTableApi } from '../../logic/trackTable';

const props = defineProps<{
    rows: LibraryTrackItem[];
    sort: TrackSort;
    selectedIndex: number;
    playingPath: string | null;
    playing: boolean;
}>();
const emit = defineEmits<{
    'update:sort': [TrackSort];
    'update:selectedIndex': [number];
    play: [string];
    openTag: [string];
    reveal: [string];
}>();
const search = defineModel<string | null>('search', { default: '' });
const { t } = useI18n();

const table = ref<TrackTableApi | null>(null);
const inspectorOpen = ref(true);
const selected = computed(() => props.rows[props.selectedIndex] ?? null);
watch(selected, s => { if (s) requestTrackWaves([s.trackId]); });

const facts = computed(() => {
    const s = selected.value;
    if (!s) return [];
    return [
        { label: t('library.insp.album'), value: s.album || '—' },
        { label: t('tracks.colGenre'), value: s.genre || '—' },
        { label: t('library.insp.year'), value: s.year ? String(s.year) : '—' },
        { label: t('library.insp.format'), value: (s.format ?? s.path.split('.').pop() ?? '').toUpperCase() },
        { label: t('library.insp.analyzed'), value: s.analyzed ? '✓' : t('library.insp.notAnalyzed') },
    ];
});

defineExpose({ scrollTo: (i: number) => table.value?.scrollTo(i) });
</script>

<style scoped>
.lib-tracks {
    display: flex;
    flex: 1 1 auto;
    min-height: 0;
    min-width: 0;
}
.lib-tracks__main {
    display: flex;
    flex-direction: column;
    flex: 1 1 auto;
    min-width: 0;
    min-height: 0;
}
.lib-tracks__toolbar {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-2) var(--space-4);
}
.lib-tracks__search { flex: 0 1 calc(10 * var(--space-7)); min-width: 0; }
.lib-tracks__count { color: var(--text-2); font-size: var(--fs-sm); }
.lib-tracks__table { flex: 1 1 auto; }
.lib-tracks__readouts {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3);
}
.lib-tracks__readout {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
}
.lib-tracks__label {
    font-size: var(--fs-xs);
    color: var(--text-3);
    text-transform: uppercase;
    letter-spacing: 0.04em;
}
.lib-tracks__wave { height: var(--control-h); }
.lib-tracks__facts {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    margin: 0;
    font-size: var(--fs-sm);
}
.lib-tracks__facts dt { color: var(--text-3); }
.lib-tracks__facts dd { margin: 0; color: var(--text-1); }
.lib-tracks__hint { color: var(--text-2); font-size: var(--fs-sm); }
</style>
