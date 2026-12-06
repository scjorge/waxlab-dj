<!-- Developer page (DevTools → UI gallery, route /ui-gallery): every layout component of
     components/ui in a dialog of each size, with long labels, long paths and many options. The
     layout probe and the visual baselines run on it (client/e2e/dialogs.ts). The texts are test
     data, not translated. -->
<template>
<div class='ui-gallery'>
    <div class='text-subtitle1 text-weight-bold text-primary'>UI gallery</div>
    <div class='text-caption text-grey-5'>components/ui · docs/refactor/layout/01-target.md</div>
    <div class='ui-gallery__sizes'>
        <q-btn
            v-for='s in SIZES' :key='s'
            outline no-caps color='primary'
            :label='`Dialog ${s}`'
            :data-test='`gallery-${s}`'
            @click='size = s; open = true'
        />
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

        <div class='text-caption text-grey-5'>Destination (keep end):</div>
        <WlPathText :value='path' class='text-primary text-caption' data-test='gallery-path' />
        <div class='text-caption text-grey-5'>Destination (keep start):</div>
        <WlPathText :value='path' keep='start' class='text-caption' />

        <template #actions>
            <q-btn flat no-caps color='grey-5' label='Cancel' v-close-popup />
            <q-btn unelevated no-caps color='primary' text-color='black' class='text-weight-bold' icon='mdi-export' label='Export mixdown' />
        </template>
    </WlDialog>
</div>
</template>

<script lang='ts' setup>
import { reactive, ref } from 'vue';
import { WlDialog, WlFormGrid, WlPathText, WlSection, WlSegmented, WlSlider } from '../components/ui';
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
const tags = reactive<Record<string, string>>({ title: 'Final Mixdown', artist: 'Someone', album: '', genre: 'House', bpm: '124', key: '8A' });
</script>

<style scoped>
.ui-gallery { display: flex; flex-direction: column; gap: var(--space-3); padding: var(--space-6); }
.ui-gallery__sizes { display: flex; flex-wrap: wrap; gap: var(--space-3); }
</style>
