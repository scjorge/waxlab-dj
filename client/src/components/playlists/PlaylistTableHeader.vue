<!-- The playlist table's header, managed like Tag's: a click sorts (asc → desc → manual order), a
     drag moves the column, the right edge resizes it (double click: its default width) and a
     right click opens the menu that shows, hides or adds columns. -->
<template>
<div class='plh qt-list-header wl-bg-1 text-caption text-weight-medium wl-text-2 text-uppercase' data-test='pl-head'>
    <div class='plh__row'>
        <div class='plh__fixed plt-col-play' />
        <div class='plh__fixed plt-col-pos qt-sort-label' @click='sortBy = "manual"'>#</div>
        <div class='plh__fixed plt-col-status qt-sort-label' @click='toggleSort("status")'>
            <q-icon name='mdi-check-circle-outline' size='14px' :color='sortBy === "status" ? "primary" : "wl-2"' />
            <q-tooltip>{{ fieldLabel('status') }}</q-tooltip>
        </div>
        <div
            v-for='id in visible'
            :key='id'
            :data-col-id='id'
            class='qt-header-cell plt-cell text-no-wrap'
            :class='[`plt-cell--${plColumn(id).align}`, { "qt-col-drag-over": dragOverId === id, "qt-col-dragging": draggingId === id }]'
            :style='{ width: `var(--plw-${id})` }'
            :data-test='`pl-head-${id}`'
            @mousedown='(e: MouseEvent) => startReorder(e, id)'
        >
            <span class='ellipsis' :class='{ "qt-sort-label": plColumn(id).sortable, "wl-text-1": sortBy === id }' @click='onSort(id)'>{{ t(plColumn(id).label) }}</span>
            <q-icon v-if='sortBy === id' :name='sortDir === "asc" ? "mdi-arrow-up" : "mdi-arrow-down"' size='12px' color='primary' class='plh__sort' />
            <div class='qt-col-resizer' @mousedown.stop.prevent='(e: MouseEvent) => startColResize(id, e)' @dblclick.stop='resetWidth(id)' />
        </div>
        <div class='plh__fixed plt-col-actions' />
    </div>

    <!-- Column chooser -->
    <q-menu touch-position context-menu>
        <q-list class='wl-menu-lg' dense data-test='pl-columns-menu'>
            <q-item-label header class='text-primary text-bold text-uppercase'>{{ t('qt.cols.title') }}</q-item-label>
            <q-item v-for='c in PL_COLUMNS' :key='c.id' tag='label' dense :disable='c.id === locked'>
                <q-item-section side>
                    <q-checkbox dense :model-value='isShown(c.id)' :disable='c.id === locked' @update:model-value='toggle(c.id)' />
                </q-item-section>
                <q-item-section>{{ t(c.label) }}</q-item-section>
            </q-item>
            <q-separator class='q-my-xs' />
            <q-item clickable v-close-popup @click='reset'>
                <q-item-section side><q-icon name='mdi-restore' size='xs' /></q-item-section>
                <q-item-section>{{ t('qt.cols.reset') }}</q-item-section>
            </q-item>
        </q-list>
    </q-menu>
</div>
</template>

<script lang='ts' setup>
import { fieldLabel } from '../../scripts/i18n';
import { PL_COLUMNS, plColumn, type PlColumnId } from '../../logic/plColumns';
import { useColumnReorder } from '../../composables/useColumnReorder';
import { usePlaylistColumns } from './usePlaylistColumns';
import { usePlaylistsView } from './context';

const { t, sortBy, sortDir, toggleSort } = usePlaylistsView();
const { visible, locked, isShown, startColResize, resetWidth, move, toggle, reset } = usePlaylistColumns();
const { draggingId, dragOverId, startReorder, takeClick } = useColumnReorder(move);

function onSort(id: PlColumnId) {
    if (takeClick() && plColumn(id).sortable) toggleSort(id);
}
</script>

<style scoped>
.plh__row { display: flex; align-items: center; min-width: max-content; height: var(--control-h); }
.plh__fixed { flex: none; display: flex; align-items: center; justify-content: center; }
.plh__sort { margin-left: var(--space-1); flex: none; }
</style>
