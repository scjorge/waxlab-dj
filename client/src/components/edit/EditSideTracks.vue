<!-- Left panel, Tracks mode: track headers (name, colour, mute / solo, volume, pan) (Edit screen) -->
<template>
<div class='col edit-tracks-scroll' ref='trackScrollRef' @scroll='onTrackScroll'>
    <div
        v-for='(tr, ti) in tracks'
        :key='tr.id'
        class='edit-track-header column justify-between q-pa-xs'
        :class='{ "edit-track-active": tr.id === activeTrackId }'
        @click='activeTrackId = tr.id'
    >
        <div class='row items-center justify-between no-wrap' style='width: 100%; max-width: 100%; min-width: 0; overflow: hidden; gap: var(--space-2);'>
            <div class='col row items-center no-wrap' style='min-width: 0; overflow: hidden;'>
                <div class='edit-track-color' :style='{ background: getTrackVerticalColor(tr) }'></div>
                <span
                    class='edit-track-name text-caption text-bold text-white q-ml-xs cursor-pointer'
                    @dblclick.stop='renameTrack(tr)'
                >
                    {{ tr.name }}
                    <q-tooltip>{{ t('edit.renameTip', { name: tr.name }) }}</q-tooltip>
                </span>
                <q-btn dense flat round size='xs' icon='mdi-pencil-outline' color='grey-6' style='flex-shrink: 0;' @click.stop='renameTrack(tr)' />
            </div>
            <div class='row items-center no-wrap' style='flex-shrink: 0;'>
                <q-btn
                    dense
                    :flat='!tr.muted'
                    :unelevated='tr.muted'
                    round
                    size='xs'
                    :color='tr.muted ? "grey-3" : "grey-6"'
                    :text-color='tr.muted ? "black" : undefined'
                    label='M'
                    @click.stop='toggleMute(tr)'
                >
                    <q-tooltip>Mute</q-tooltip>
                </q-btn>
                <q-btn
                    dense
                    :flat='!tr.solo'
                    :unelevated='tr.solo'
                    round
                    size='xs'
                    :color='tr.solo ? "grey-3" : "grey-6"'
                    :text-color='tr.solo ? "black" : undefined'
                    label='S'
                    @click.stop='toggleSolo(tr)'
                >
                    <q-tooltip>Solo</q-tooltip>
                </q-btn>
                <q-btn
                    v-if='tracks.length > 1'
                    dense
                    flat
                    round
                    size='xs'
                    icon='mdi-close'
                    color='grey-6'
                    @click.stop='removeTrack(ti)'
                />
            </div>
        </div>

        <div class='row items-center wl-gap-xs q-px-xs'>
            <span class='text-caption text-grey-5' style='font-size: var(--fs-2xs);'>Vol</span>
            <q-slider
                v-model='tr.volumeDb'
                :min='-24'
                :max='6'
                :step='0.5'
                dense
                color='grey-4'
                class='col'
                @update:model-value='updateLiveTrackMix(); draw()'
                @dblclick.stop='tr.volumeDb = 0; updateLiveTrackMix(); draw()'
            />
            <span class='monospace text-grey-4 est-dur'>
                {{ tr.volumeDb >= 0 ? '+' : '' }}{{ tr.volumeDb.toFixed(0) }}dB
            </span>
        </div>

        <div class='row items-center wl-gap-xs q-px-xs'>
            <span class='text-caption text-grey-5' style='font-size: var(--fs-2xs);'>Pan</span>
            <q-slider
                v-model='tr.pan'
                :min='-1'
                :max='1'
                :step='0.05'
                dense
                color='grey-4'
                class='col'
                @update:model-value='updateLiveTrackMix()'
                @dblclick.stop='tr.pan = 0; updateLiveTrackMix()'
            />
            <span class='monospace text-grey-4 est-dur'>
                {{ Math.abs(tr.pan) < 0.05 ? 'C' : (tr.pan < 0 ? `${Math.round(-tr.pan * 100)}L` : `${Math.round(tr.pan * 100)}R`) }}
            </span>
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import { useEditor } from './context';

const {
    t, tracks, activeTrackId, trackScrollRef, updateLiveTrackMix, removeTrack, toggleMute, toggleSolo,
    renameTrack, getTrackVerticalColor, onTrackScroll, draw,
} = useEditor();
</script>

<style scoped src='../../views/Edit.css'></style>

<style scoped>
/* A track's length in the side list: "00:00", right aligned */
.est-dur { font-size: var(--fs-2xs); width: 38px; text-align: right; }
</style>
