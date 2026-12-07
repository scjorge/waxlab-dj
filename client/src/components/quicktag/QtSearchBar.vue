<!-- Search, filter toggle, "to do" filter, counts and autosave (Tag screen) -->
<template>
<div class='q-mt-xs q-mb-xs wl-text-2 row items-center no-wrap qt-fixed-section'>
    <!-- Where the list comes from, and the folder's library button -->
    <QtPlaceLabel class='col-auto q-pl-md' />

    <!-- Search -->
    <div class="col-auto q-pl-md">
        <q-input class='qsb-search'
            dense outlined clearable
            :model-value='filter'
            :placeholder='t("playlists.filterPlaceholder")'
            @update:model-value='(v: string | number | null) => { filter = v == null ? "" : String(v); filterTracks(); }'
        >
            <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
        </q-input>
    </div>

    <!-- Filter builder toggle -->
    <div class="col-auto row items-center no-wrap q-pl-xs">
        <q-btn
            dense
            flat
            round
            icon='mdi-filter-variant'
            :color='showFilterBuilder || activeRuleCount > 0 ? "primary" : "wl-1"'
            @click='showFilterBuilder = !showFilterBuilder'
        >
            <q-badge v-if='activeRuleCount > 0' color='primary' text-color='black' floating>{{ activeRuleCount }}</q-badge>
            <q-tooltip>{{ t('qt.filter.tooltip') }}</q-tooltip>
        </q-btn>
    </div>

    <q-btn-dropdown
        flat dense no-caps size='sm'
        :color='pendingFilter ? "amber-5" : "wl-1"'
        :icon='pendingFilter ? "mdi-filter-check" : "mdi-filter-check-outline"'
        :label='pendingFilter ? t(`library.dash.${pendingFilter}`) : undefined'
        class='col-auto q-ml-xs'
        content-class='wl-bg-1'
    >
        <q-tooltip v-if='!pendingFilter'>{{ t('library.dash.pending') }}</q-tooltip>
        <q-list class='wl-menu-md' dense>
            <q-item-label header class='text-uppercase wl-text-2 q-py-sm'>{{ t('library.dash.pending') }}</q-item-label>
            <q-item clickable v-close-popup :active='!pendingFilter' active-class='text-primary' @click='setPendingFilter(null)'>
                <q-item-section>{{ t('qt.pending.all') }}</q-item-section>
                <q-item-section side class='monospace'>{{ $1t.quickTag.value.tracks.length }}</q-item-section>
            </q-item>
            <q-separator dark />
            <q-item
                v-for='o in PENDING_OPTIONS'
                :key='o.value'
                clickable v-close-popup
                :active='pendingFilter === o.value'
                active-class='text-primary'
                @click='setPendingFilter(o.value)'
            >
                <q-item-section class='wl-icon-slot' avatar><q-icon :name='o.icon' size='18px' /></q-item-section>
                <q-item-section>{{ t(o.label) }}</q-item-section>
                <q-item-section side class='monospace'>{{ pendingCounts[o.value] }}</q-item-section>
            </q-item>
        </q-list>
    </q-btn-dropdown>

    <!-- A loaded playlist: harmony and similarity with the playing track, as on the Playlists screen -->
    <template v-if='isPlaylistLoaded'>
        <q-separator vertical dark class='q-mx-sm qsb-sep' />
        <MatchHighlightControls class='col-auto' :hl='matches.hl' :match-count='matches.matchCount.value' />
    </template>

    <q-separator vertical dark class='q-mx-sm qsb-sep' />

    <!-- Loaded / Filtered / Status info -->
    <div class='col-auto row items-center no-wrap q-mr-md text-caption wl-text-2' style='gap: var(--space-4);'>
        <span>
            {{ t('qt.loadedFiles') }}
            <span class='monospace text-bold wl-text-1'>{{$1t.quickTag.value.tracks.length}}</span>
        </span>
        <span>
            {{ t('qt.filtered') }}
            <span class='monospace text-bold wl-text-1'>{{tracks.length}}</span>
        </span>
        <span v-if='$1t.quickTag.value.failed.length != 0'>
            {{ t('qt.failedToLoad') }}
            <span class='monospace text-bold text-red-4' @click='failedDialog = true'>{{$1t.quickTag.value.failed.length}}
                <span class='text-weight-medium show-link cursor-pointer'>{{ t('qt.showDetails') }}</span>
            </span>
        </span>
        <q-btn
            v-if='isPlaylistLoaded'
            flat dense no-caps size='xs'
            icon='mdi-refresh'
            color='primary'
            :label='t("qt.refreshPlaylist")'
            @click='refreshActivePlaylist()'
        />
        <span
            v-else-if='!isSpecialCollection && $1t.settings.value.path && !$1t.quickTag.value.isStreamingPath($1t.settings.value.path)'
            class='text-caption cursor-pointer show-link text-weight-medium'
            @click='$1t.loadQuickTag(undefined, false)'
        >
            {{ t('qt.showAll') }}
        </span>
        <q-icon
            v-if='!isSpecialCollection && $1t.settings.value.path && !$1t.quickTag.value.isStreamingPath($1t.settings.value.path) && !$1t.quickTag.value.isLimited($1t.settings.value.path) && $1t.quickTag.value.tracks.length > 0'
            name='mdi-check-circle-outline'
            size='16px'
            color='primary'
        >
            <q-tooltip>{{ t('qt.allLoaded') }}</q-tooltip>
        </q-icon>
    </div>

    <q-separator vertical dark class='q-mr-sm qsb-sep' />
    <q-btn
        flat dense round size='sm'
        icon='mdi-content-save-check-outline'
        :color='$1t.settings.value.quickTag.autosave ? "primary" : "wl-2"'
        class='col-auto'
        @click='$1t.settings.value.quickTag.autosave = !$1t.settings.value.quickTag.autosave; $1t.saveSettings(false)'
    >
        <q-tooltip>{{ t('settings.gen.autosave') }}</q-tooltip>
    </q-btn>
    <q-btn
        flat dense round size='sm'
        icon='mdi-page-layout-sidebar-right'
        :color='$1t.settings.value.quickTag.tagLayout ? "primary" : "wl-2"'
        :aria-pressed='$1t.settings.value.quickTag.tagLayout'
        class='col-auto q-mr-sm'
        data-test='qt-tag-layout'
        @click='toggleTagLayout'
    >
        <q-tooltip>{{ t('qt.tagLayout') }}</q-tooltip>
    </q-btn>
</div>
</template>

<script lang='ts' setup>
import { nextTick } from 'vue';
import QtPlaceLabel from './QtPlaceLabel.vue';
import MatchHighlightControls from '../playlists/MatchHighlightControls.vue';
import { useQuickTagView } from './context';

const {
    $1t, t, PENDING_OPTIONS, pendingFilter, pendingCounts, setPendingFilter, isPlaylistLoaded,
    isSpecialCollection, refreshActivePlaylist, filter, failedDialog, showFilterBuilder,
    activeRuleCount, filterTracks, tracks, matches,
} = useQuickTagView();

/** Shows or hides the inspector and the mood / genre bars; the list takes the room */
function toggleTagLayout() {
    $1t.settings.value.quickTag.tagLayout = !$1t.settings.value.quickTag.tagLayout;
    $1t.saveSettings(false);
    nextTick(() => window.dispatchEvent(new Event('panelresize')));
}
</script>

<style scoped>
/* The search field of the bar */
.qsb-search { width: 270px; }
/* The short lines between the groups of the bar */
.qsb-sep { height: 22px; align-self: center; }
</style>
