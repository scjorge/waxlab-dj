<template>
<div class='qt-root' :style='{ height: qtRootHeight }'>
    <QtSearchBar />

    <!-- Grouped column filters -->
    <QtFilterBuilder v-if='showFilterBuilder' />

    <!-- Active folder streaming load progress bars -->
    <QtLoadProgress v-if='$1t.quickTag.value.loadJobs.length > 0 || libState.scanning' />

    <!-- Track Actions (left) + Tools (right), wraps cleanly on smaller screens -->
    <QtBatchBar />

    <!-- Column header (fixed above scroll area) -->
    <div v-if='$1t.quickTag.value.tracks.length > 0' class='qt-fixed-section' style='overflow: hidden;'>
        <div :style='[{ width: tracklistWidth, transform: `translateX(${-tracklistScrollLeft}px)` }, columnWidthVars]'>
            <QuickTagListHeader
                thin
                :sort-option='sortOption'
                :sort-descending='sortDescending'
                :show-order-col='isPlaylistLoaded'
                @sort='sort'
                @resized='fixTracklistWidth()'
            ></QuickTagListHeader>
        </div>
    </div>

    <!-- Tracks (virtualized for 40k+ track libraries) -->
    <q-virtual-scroll
        v-if='$1t.quickTag.value.tracks.length > 0 && tracks.length > 0'
        ref='virtualScrollRef'
        class='tracklist qt-tracklist-flex'
        :style='columnWidthVars'
        :items='tracks'
        :virtual-scroll-item-size='32'
        :virtual-scroll-slice-size='50'
        @scroll='onScroll'
        v-slot='{ item, index: i }'
    >
        <div
            :key='item.path'
            :data-qt-pl-idx='i'
            style='height: 32px; min-width: max-content;'
            :class='{
                "qt-pl-dragging": plTrackDrag.active && plTrackDrag.fromIdx === i,
                "qt-pl-drop-before": plTrackDrag.active && plTrackDrag.overIdx === i && plTrackDrag.position === "before",
                "qt-pl-drop-after": plTrackDrag.active && plTrackDrag.overIdx === i && plTrackDrag.position === "after",
            }'
            :style='{ width: tracklistWidth }'
            @mousedown.left='onPlaylistTrackMouseDown(i, item, $event)'
            @click='(e: MouseEvent) => onTrackRowClick(item, e)'
        >
            <QuickTagTileThin
                :track='item'
                :odd='i % 2 == 1'
                :no-art-cache='noArtCacheList.includes(item.path)'
                :order-index='isPlaylistLoaded ? i : undefined'
                :row-index='i'
                :can-reorder='canReorderPlaylist'
                :analyzed='analyzedPathSet.has(item.path)'
            ></QuickTagTileThin>
            <QuickTagContextMenu 
                @manual-tag="onManualTag(contextTargetPaths(item.path))"
                @auto-rename="openAutoRenameDialog(contextTargetPaths(item.path))"
                @loudness="openLoudnessDialog(contextTargetPaths(item.path))"
                @edit-tags="onEditTags(item.path)"
                @convert="onConvertOrBatch(contextTargetPaths(item.path))"
                @analyzer="openAnalyzerDialog(contextTargetPaths(item.path))"
                @repair="openRepairDialog(contextTargetPaths(item.path))"
                @spectrogram="onSpectrogram(item.path)"
                @similar="openSimilarDialog(item.path)"
                :path="item.path"
            ></QuickTagContextMenu>
        </div>
    </q-virtual-scroll>

    <!-- No results -->
    <div v-else-if='$1t.quickTag.value.tracks.length > 0 && tracks.length == 0' class='tracklist qt-tracklist-flex'>
        <div class='text-center text-h5 text-grey-6 q-my-lg'>{{ t('qt.noResults') }}</div>
    </div>

    <div v-if='$1t.quickTag.value.tracks.length == 0' class='qtbg-container qt-full-height'>
        <!-- Loading -->
        <div v-if='$1t.lock.value.locked' class='row justify-center'>
            <q-circular-progress indeterminate color='primary' size='64px'></q-circular-progress>
        </div>

        <!-- Empty state -->
        <div v-if='!$1t.lock.value.locked' class='text-center text-subtitle1 text-grey-5'>
            {{ t('qt.noTracksFound') }}
        </div>
    </div>
            
    
    <!-- Save dialog -->
    <q-dialog v-model='saveDialog'>
        <q-card>
            <q-card-section>
                <div class='text-h6 text-grey-3'>{{ t('qt.unsaved.title') }}</div>
            </q-card-section>
            <q-card-section>
                <div class='text-grey-3'>{{ t('qt.unsaved.msg') }}</div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn color='red' flat text @click='saveDialogCallback(false)'>{{ t('qt.unsaved.discard') }}</q-btn>
                <q-btn color='primary' flat text @click='saveDialogCallback(true)' ref='saveButton'>{{ t('common.save') }}</q-btn>
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Note tag dialog -->
    <q-dialog v-model='noteDialog' @show='onNoteDialogShow'>
        <q-card v-if='$1t.quickTag.value.track'>
            <q-card-section>
                <div class='text-h6'>{{ t('qt.note.title') }}</div>
            </q-card-section>
            <q-card-section>
                <q-input
                    filled
                    dense
                    :label="t('qt.note.label')"
                    style='width: 256px;'
                    :model-value='$1t.quickTag.value.track.getNote()'
                    @update:model-value='(d: any) => $1t.quickTag.value.track!.setNote(d)'
                    @keyup.enter="noteDialog = false"
                    ref='noteDialogInput'
                ></q-input>
            </q-card-section>
        </q-card>
    </q-dialog>

    <!-- Failed files dialog -->
    <q-dialog v-model='failedDialog'>
        <q-card class='q-pa-md'>
            <q-card-section>
                <div class='text-subtitle2 text-bold text-center text-red'>{{ t('qt.failed.title') }}</div>
            </q-card-section>
            <q-card-section>
                <div>
                    <div v-for='failed in $1t.quickTag.value.failed' :key='failed.path' class='q-my-sm'>
                        <div class='text-subtitle3 text-grey-4 monospace'>{{failed.path}}</div>
                        <div class='text-body2 text-red'>{{failed.error}}</div>
                    </div>
                </div>
            </q-card-section>
            <q-card-section horizontal>
                <q-space></q-space>
                <q-btn flat color='primary' @click='failedDialog = false'>{{ t('common.close') }}</q-btn>
            </q-card-section>
        </q-card>
    </q-dialog>

    <!-- Manual Tagger -->
    <ManualTag :path='manualTagPath' @exit='onManualTagDone'></ManualTag>

    <!-- Tag editor -->
    <TagEditorDialog :path='editTagsPath' @exit='onEditTagsDone'></TagEditorDialog>

    <!-- Spectrogram dialog -->
    <SpectrogramDialog ref='spectrogramRef' />

    <!-- Tool dialogs -->
    <QtAutoTagDialog ref='autoTagTool' />
    <QtRenameDialog ref='renameTool' />
    <QtLoudnessDialog ref='loudnessTool' />
    <QtAnalyzerDialog ref='analyzerTool' />
    <QtRepairDialog ref='repairTool' />
    <QtBatchConvertDialog ref='batchConvertTool' />
    <QtConvertDialog ref='convertTool' />

    <!-- Similar tracks dialog -->
    <SimilarTracksDialog v-model='similarDialog' :track-path='similarTrackPath' />

    <!-- Floating drag pill for playlist reorder -->
    <div
        v-if='plTrackDrag.active'
        class='qt-pl-drag-ghost row items-center q-px-sm q-py-xs rounded-borders text-caption text-white'
        :style='{ left: `${plTrackDrag.x + 12}px`, top: `${plTrackDrag.y + 12}px` }'
    >
        <q-icon name='mdi-drag' size='xs' class='q-mr-xs text-primary' />
        {{ plTrackDrag.name }}
    </div>

</div>
</template>

<script lang='ts' setup>
// The Tag screen (Quick Tag list). State and actions live in components/quicktag/context.ts; the
// parts are in components/quicktag (bars, filter builder, tool dialogs).
import { libraryState as libState } from '../scripts/library';
import ManualTag from '../components/ManualTag.vue';
import TagEditorDialog from '../components/TagEditorDialog.vue';
import QuickTagTileThin from '../components/QuickTagTileThin.vue';
import QuickTagListHeader from '../components/QuickTagListHeader.vue';
import QuickTagContextMenu from '../components/QuickTagContextMenu.vue';
import SimilarTracksDialog from '../components/SimilarTracksDialog.vue';
import SpectrogramDialog from '../components/SpectrogramDialog.vue';
import QtSearchBar from '../components/quicktag/QtSearchBar.vue';
import QtFilterBuilder from '../components/quicktag/QtFilterBuilder.vue';
import QtLoadProgress from '../components/quicktag/QtLoadProgress.vue';
import QtBatchBar from '../components/quicktag/QtBatchBar.vue';
import QtAutoTagDialog from '../components/quicktag/tools/QtAutoTagDialog.vue';
import QtRenameDialog from '../components/quicktag/tools/QtRenameDialog.vue';
import QtLoudnessDialog from '../components/quicktag/tools/QtLoudnessDialog.vue';
import QtAnalyzerDialog from '../components/quicktag/tools/QtAnalyzerDialog.vue';
import QtRepairDialog from '../components/quicktag/tools/QtRepairDialog.vue';
import QtBatchConvertDialog from '../components/quicktag/tools/QtBatchConvertDialog.vue';
import QtConvertDialog from '../components/quicktag/tools/QtConvertDialog.vue';
import { provideQuickTagView } from '../components/quicktag/context';

const {
    $1t, t, autoTagTool, renameTool, loudnessTool, analyzerTool, repairTool, batchConvertTool,
    convertTool, spectrogramRef, onManualTag, openAutoRenameDialog, openLoudnessDialog,
    openAnalyzerDialog, openRepairDialog, onSpectrogram, analyzedPathSet, isPlaylistLoaded,
    canReorderPlaylist, similarDialog, similarTrackPath, openSimilarDialog, contextTargetPaths,
    onConvertOrBatch, saveDialog, noteDialog, sortDescending, sortOption, failedDialog, manualTagPath,
    editTagsPath, noArtCacheList, saveDialogCallback, noteDialogInput, onNoteDialogShow, sort,
    showFilterBuilder, tracklistScrollLeft, onScroll, onEditTags, onEditTagsDone, onManualTagDone,
    virtualScrollRef, tracklistWidth, columnWidthVars, fixTracklistWidth, tracks, saveButton,
    qtRootHeight, plTrackDrag, onTrackRowClick, onPlaylistTrackMouseDown,
} = provideQuickTagView();
</script>

<style lang='scss' src='./QuickTag.scss'></style>
