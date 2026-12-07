<!-- Tag › the inspector (redesign phase 5, ADR 004): the selected track (or how many are selected),
     its BPM, key, energy and waveform, then the custom tag checkboxes and the note
     (QuickTagRight). Open or folded as the old right panel was (sidePanels.quickTagRight.hidden). -->
<template>
<WlInspector
    :open='open'
    :title='title'
    :subtitle='subtitle'
    :width='width'
    class='qt-inspector'
    @update:open='setOpen'
    @update:width='setWidth'
>
    <template v-if='single'>
        <div class='qt-inspector__readouts'>
            <WlStat :label='t("tracks.colBpm")' :value='single.bpm ? Math.round(single.bpm) : "—"' />
            <div class='qt-inspector__readout'>
                <span class='qt-inspector__label'>{{ t('tracks.colKey') }}</span>
                <WlKeyBadge :value='single.key ?? ""' />
            </div>
            <div class='qt-inspector__readout'>
                <span class='qt-inspector__label'>{{ t('tracks.colEnergy') }}</span>
                <WlEnergyMeter :value='single.energy || null' :max='5' :bars='5' />
            </div>
        </div>
        <WlMiniWave class='qt-inspector__wave' :peaks='peaks' />
    </template>
    <WlSection :title='t("qt.insp.customTags")'>
        <QuickTagRight class='qt-inspector__tags' />
    </WlSection>
    <template #empty>
        <div class='qt-inspector__hint'>{{ t('qt.insp.none') }}</div>
    </template>
</WlInspector>
</template>

<script lang='ts' setup>
import { computed, watch } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { libraryState } from '../../scripts/library';
import { quickTag } from '../../stores/quicktag';
import { saveSettings, settings } from '../../stores/settings';
import { requestTrackWaves, trackWaves } from '../../stores/trackWaves';
import QuickTagRight from '../QuickTagRight.vue';
import { WlEnergyMeter, WlInspector, WlKeyBadge, WlMiniWave, WlSection, WlStat } from '../ui';

const { t } = useI18n();

const open = computed(() => !settings.value.sidePanels.quickTagRight.hidden);
function setOpen(v: boolean) {
    settings.value.sidePanels.quickTagRight.hidden = !v;
    saveSettings(false);
    // The list's width changes with the panel
    window.dispatchEvent(new Event('panelresize'));
}

/** The dragged width (sidePanels.quickTagRight.width); the old drawer's 200 px default, or any
 *  narrower value, means none was dragged yet: the inspector's responsive width */
const width = computed(() => {
    const w = settings.value.sidePanels.quickTagRight.width;
    return w > 200 ? w : null;
});
function setWidth(w: number) {
    settings.value.sidePanels.quickTagRight.width = w;
    saveSettings(false);
}

const selected = computed(() => quickTag.value.track.tracks);
const single = computed(() => (selected.value.length === 1 ? selected.value[0] : null));
const title = computed(() => {
    if (single.value) return single.value.title || single.value.path.split(/[\\/]/).pop() || '';
    return selected.value.length > 1 ? t('qt.insp.selected', { n: selected.value.length }) : '';
});
const subtitle = computed(() => single.value?.artists.join(', ') ?? '');

/** The waveform comes from the library: a Tag file has it once the library indexed and analysed it */
const trackIdByPath = computed(() => new Map(libraryState.tracks.map(tr => [tr.path, tr.trackId])));
const trackId = computed(() => (single.value ? trackIdByPath.value.get(single.value.path) ?? null : null));
const peaks = computed(() => (trackId.value ? trackWaves.get(trackId.value) ?? null : null));
watch(trackId, id => { if (id) requestTrackWaves([id]); }, { immediate: true });
</script>

<style scoped>
.qt-inspector__readouts {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3);
}
.qt-inspector__readout {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
}
.qt-inspector__label {
    font-size: var(--fs-xs);
    color: var(--text-3);
    text-transform: uppercase;
    letter-spacing: 0.04em;
}
.qt-inspector__wave { height: var(--control-h); }
.qt-inspector__hint { color: var(--text-2); font-size: var(--fs-sm); }
/* QuickTagRight brings its own padding from when it was a drawer */
.qt-inspector__tags { padding: 0 !important; }
</style>
