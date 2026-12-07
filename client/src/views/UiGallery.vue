<!-- Developer page (DevTools → UI gallery, route /ui-gallery): every layout component of
     components/ui in a dialog of each size, with long labels, long paths and many options. The
     layout probe and the visual baselines run on it (client/e2e/dialogs.ts). The texts are test
     data, not translated. -->
<template>
<div class='ui-gallery'>
    <div class='text-subtitle1 text-weight-bold text-primary'>UI gallery</div>
    <div class='text-caption wl-text-2'>components/ui · ADR 001, ADR 005</div>
    <div class='ui-gallery__sizes'>
        <q-btn
            v-for='s in SIZES' :key='s'
            outline no-caps color='primary'
            :label='`Dialog ${s}`'
            :data-test='`gallery-${s}`'
            @click='size = s; open = true'
        />
    </div>

    <div class='ui-gallery__display' data-test='gallery-display'>
        <WlCard title='WlCard hero with WlStat' caption='variant hero, padding lg' icon='mdi-export-variant' variant='hero' padding='lg' class='ui-gallery__wide'>
            <template #extra><WlChip label='Synced' icon='mdi-check' tone='ok' /></template>
            <div class='ui-gallery__stats'>
                <WlStat label='Tracks' :value='12450' caption='+32 this week' size='lg' />
                <WlStat label='Playlists' :value='86' caption='3 smart' size='lg' />
                <WlStat label='Pending' :value='14' caption='since the last sync' tone='warn' size='lg' />
                <WlStat label='Errors' :value='0' tone='ok' size='lg' />
            </div>
        </WlCard>

        <WlCard title='WlProgress and WlSteps'>
            <WlProgress :value='0.42' label='Copying 42 of 100 tracks to a destination with a long name' show-percent />
            <WlProgress :value='null' label='Waiting for Music' tone='info' />
            <div class='ui-gallery__row'>
                <WlProgress :value='0.7' variant='ring' label='Ring' />
                <WlProgress :value='null' variant='ring' label='Ring indeterminate' tone='warn' />
            </div>
            <WlSteps :steps='STEPS' />
        </WlCard>

        <WlCard title='WlChip, WlKeyBadge, WlEnergyMeter, WlIcon'>
            <div class='ui-gallery__row'>
                <WlChip label='Neutral' />
                <WlChip v-for='f in FILTERS' :key='f' :label='f' clickable :selected='filters.has(f)' @click='toggle(f)' />
                <WlChip label='Removable' removable icon='mdi-tag-outline' tone='accent' />
            </div>
            <div class='ui-gallery__row'>
                <WlKeyBadge v-for='k in KEYS' :key='k' :value='k' />
                <WlKeyBadge value='8A' size='sm' />
            </div>
            <div class='ui-gallery__row'>
                <WlEnergyMeter v-for='e in [2, 5, 8, 10]' :key='e' :value='e' :label='`Energy ${e}`' />
                <WlEnergyMeter :value='null' />
            </div>
            <div class='ui-gallery__row'>
                <WlIcon v-for='t in TONES' :key='t' name='mdi-circle-slice-5' :tone='t' :label='t' />
                <WlIcon name='mdi-music-note-outline' size='sm' />
                <WlIcon name='mdi-music-note-outline' size='lg' />
            </div>
        </WlCard>

        <WlCard title='WlTimeline'>
            <WlTimeline :items='HISTORY' />
        </WlCard>

        <WlCard title='WlEmptyState' variant='flat'>
            <WlEmptyState icon='mdi-folder-music-outline' title='No library folders yet' text='Add one or more folders to define your library. Discovery and smart playlists only see tracks inside them.'>
                <template #actions>
                    <q-btn unelevated no-caps color='primary' text-color='black' icon='mdi-folder-plus-outline' label='Add folder' />
                </template>
            </WlEmptyState>
        </WlCard>

        <WlCard title='WlSkeleton'>
            <WlSkeleton variant='rows' :count='3' />
            <WlSkeleton :count='2' />
        </WlCard>
    </div>

    <!-- The track table with 10 000 rows (the e2e test measures its scrolling) and the inspector -->
    <div class='ui-gallery__tracks' data-test='gallery-tracks'>
        <WlTrackTable
            :rows='ROWS'
            v-model:sort='sort'
            :selected-id='ROWS[picked]?.trackId ?? null'
            @select='(_r, i) => picked = i'
        />
        <WlInspector v-model:open='inspectorOpen' :title='ROWS[picked]?.title' :subtitle='ROWS[picked]?.artist'>
            <WlMiniWave :peaks='trackWaves.get(ROWS[picked]?.trackId ?? "") ?? null' :progress='0.4' />
            <WlSection title='Track'><div class='text-caption wl-text-2'>{{ ROWS[picked]?.genre }}</div></WlSection>
        </WlInspector>
    </div>

    <WlDialog v-model='open' :size='size' :title='`WlDialog ${size} with a title long enough to need an ellipsis on narrow sizes`' icon='mdi-palette-swatch-outline'>
        <WlFormGrid>
            <q-input v-model='name' dense filled label='File name of the export, a long label' />
            <q-select v-model='format' dense filled emit-value map-options :options='FORMATS' label='Output format' />
            <q-select v-model='rate' dense filled emit-value map-options :options='RATES' label='Sample rate' hint='The encoder writes 48 kHz' />
            <WlSegmented v-model='channels' :options='CHANNELS' />
            <q-input v-model='path' class='wl-span-all' dense filled label='A field across the whole row' />
        </WlFormGrid>

        <WlSection title='Segmented toggles'>
            <WlSegmented v-model='normalize' :options='NORMALIZE' data-test='gallery-normalize' />
            <WlSegmented v-model='render' :options='RENDER' />
            <WlSegmented v-model='render' :options='RENDER' dense />
        </WlSection>

        <WlSection title='Three columns'>
            <WlFormGrid :cols='3'>
                <q-input v-for='f in TAGS' :key='f' v-model='tags[f]' dense filled :label='f' />
            </WlFormGrid>
        </WlSection>

        <WlSection title='Sliders'>
            <WlSlider v-model='compression' label='Compression level of the encoder' :min='0' :max='8' />
            <WlSlider v-model='quality' label='Quality' :min='0' :max='10' />
        </WlSection>

        <WlSection title='Tags' collapsible open>
            <WlFormGrid>
                <q-input v-model='tags.artist' dense filled label='Artist' />
                <q-input v-model='tags.album' dense filled label='Album' />
            </WlFormGrid>
        </WlSection>

        <div class='text-caption wl-text-2'>Destination (keep end):</div>
        <WlPathText :value='path' class='text-primary text-caption' data-test='gallery-path' />
        <div class='text-caption wl-text-2'>Destination (keep start):</div>
        <WlPathText :value='path' keep='start' class='text-caption' />

        <template #actions>
            <q-btn flat no-caps color='wl-2' label='Cancel' v-close-popup />
            <q-btn unelevated no-caps color='primary' text-color='black' class='text-weight-bold' icon='mdi-export' label='Export mixdown' />
        </template>
    </WlDialog>
</div>
</template>

<script lang='ts' setup>
import { reactive, ref } from 'vue';
import {
    WlCard, WlChip, WlDialog, WlEmptyState, WlEnergyMeter, WlFormGrid, WlIcon, WlKeyBadge, WlPathText, WlProgress,
    WlSection, WlSegmented, WlSkeleton, WlSlider, WlStat, WlSteps, WlTimeline, type Tone,
    WlInspector, WlMiniWave, WlTrackTable,
} from '../components/ui';
import type { TrackSort } from '../components/ui/WlTrackTable.vue';
import type { TrackRow } from '../logic/trackTable';
import { trackWaves } from '../stores/trackWaves';
import type { TimelineItem } from '../components/ui/WlTimeline.vue';
import type { Step } from '../logic/uiDisplay';
import type { DialogSize } from '../components/ui/WlDialog.vue';

const SIZES: DialogSize[] = ['sm', 'md', 'lg', 'xl', '2xl'];
const FORMATS = ['WAV', 'AIFF', 'FLAC', 'MP3', 'OGG'].map(f => ({ value: f, label: f }));
const RATES = [{ value: null, label: 'Source rate' }, { value: 44100, label: '44.1 kHz' }, { value: 48000, label: '48 kHz' }];
const CHANNELS = [{ value: false, label: 'Stereo' }, { value: true, label: 'Mono' }];
const NORMALIZE = [{ value: 'off', label: 'Off' }, { value: 'loudness', label: 'Loudness (integrated LUFS)' }, { value: 'peak', label: 'Peak' }];
const RENDER = [
    { value: 'master', label: 'Master' },
    { value: 'tracks', label: 'Each track' },
    { value: 'both', label: 'Master + tracks' },
    { value: 'stems', label: 'Stems', disable: true },
];
const TAGS = ['title', 'artist', 'album', 'genre', 'bpm', 'key'] as const;
const STEPS: Step[] = [
    { label: 'Scan', state: 'done' },
    { label: 'Tracks', state: 'done' },
    { label: 'Playlists', state: 'active' },
    { label: 'Cleanup', state: 'pending' },
];
const FILTERS = ['House', 'Techno', 'Funk carioca'];
const KEYS = ['1A', '4B', '8A', '11B', 'Am', 'F#m', '—'];
const TONES: Tone[] = ['default', 'muted', 'faint', 'accent', 'ok', 'warn', 'err', 'info'];
const HISTORY: TimelineItem[] = [
    { id: 1, title: 'Synced to Apple Music', caption: '120 tracks, 8 playlists', time: '2 min ago', tone: 'ok' },
    { id: 2, title: '3 tracks edited outside the app were kept', caption: 'Open the log to see which', time: 'Yesterday', tone: 'warn' },
    { id: 3, title: 'M3U folder could not be written: the disk is full', time: 'Mon', tone: 'err' },
    { id: 4, title: 'Destination created', time: 'Last week' },
];
const filters = ref(new Set(['House']));
function toggle(f: string) {
    const next = new Set(filters.value);
    if (!next.delete(f)) next.add(f);
    filters.value = next;
}

const open = ref(false);
const size = ref<DialogSize>('md');
const name = ref('A very long project name that keeps going past the width of any field');
const format = ref('FLAC');
const rate = ref<number | null>(48000);
const channels = ref(false);
const normalize = ref('loudness');
const render = ref('both');
const compression = ref(5);
const quality = ref(8);
const path = ref('/Users/someone/Music/WaxLab/edits/a-folder-with-a-very-long-name-that-never-breaks/Final Mixdown (extended version).flac');
// 10 000 made-up tracks, with waveforms in the store so the table asks the backend for none
const GENRES = ['House', 'Techno', 'Disco', 'Funk carioca', 'Drum & bass'];
const ROWS: TrackRow[] = Array.from({ length: 10000 }, (_, i) => ({
    trackId: `gallery-${i}`,
    path: `/music/gallery/${i}.flac`,
    title: `Track ${i + 1}`,
    artist: `Artist ${(i * 7) % 113}`,
    genre: GENRES[i % GENRES.length],
    bpm: 118 + (i % 12),
    key: KEYS[i % 6],
    energy: ((i * 37) % 11) / 10,
    durationSec: 180 + ((i * 13) % 240),
}));
ROWS.forEach((r, i) => trackWaves.set(r.trackId, Array.from({ length: 120 }, (_, j) => Math.round(255 * Math.abs(Math.sin((j + i) / 9)) * (0.4 + 0.6 * ((j * 7 + i) % 5) / 4)))));
const sort = ref<TrackSort>({ by: 'title', dir: 'asc' });
const picked = ref(0);
const inspectorOpen = ref(true);
const tags = reactive<Record<string, string>>({ title: 'Final Mixdown', artist: 'Someone', album: '', genre: 'House', bpm: '124', key: '8A' });
</script>

<style scoped>
.ui-gallery { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-6); }
.ui-gallery__sizes { display: flex; flex-wrap: wrap; gap: var(--space-3); }
/* The display components on the page itself, in cards of a responsive grid */
.ui-gallery__display { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(var(--dialog-sm), 100%), 1fr)); gap: var(--space-5); align-items: start; margin-top: var(--space-5); }
.ui-gallery__wide { grid-column: 1 / -1; }
.ui-gallery__tracks { display: flex; height: calc(14 * var(--space-7)); margin-top: var(--space-5); border: 1px solid var(--line); border-radius: var(--radius-md); overflow: hidden; }
.ui-gallery__tracks > :first-child { flex: 1 1 auto; }
.ui-gallery__stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(var(--field-xs), 1fr)); gap: var(--space-5); }
.ui-gallery__row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-3); }
</style>
