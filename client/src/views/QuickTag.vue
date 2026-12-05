<template>
<div class='qt-root' :style='{ height: qtRootHeight }'>
    <div class='q-mt-xs q-mb-xs text-grey-5 row items-center no-wrap qt-fixed-section'>
        <!-- Search -->
        <div class="col-auto q-pl-md">
            <q-input
                dense outlined clearable
                :model-value='filter'
                :placeholder='t("playlists.filterPlaceholder")'
                style='width: 270px;'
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
                :color='showFilterBuilder || activeRuleCount > 0 ? "primary" : "grey-4"'
                @click='showFilterBuilder = !showFilterBuilder'
            >
                <q-badge v-if='activeRuleCount > 0' color='primary' text-color='black' floating>{{ activeRuleCount }}</q-badge>
                <q-tooltip>{{ t('qt.filter.tooltip') }}</q-tooltip>
            </q-btn>
        </div>


        <q-btn-dropdown
            flat dense no-caps size='sm'
            :color='pendingFilter ? "amber-5" : "grey-4"'
            :icon='pendingFilter ? "mdi-filter-check" : "mdi-filter-check-outline"'
            :label='pendingFilter ? t(`library.dash.${pendingFilter}`) : undefined'
            class='col-auto q-ml-xs'
            content-class='bg-darker'
        >
            <q-tooltip v-if='!pendingFilter'>{{ t('library.dash.pending') }}</q-tooltip>
            <q-list dense style='min-width: 220px;'>
                <q-item-label header class='text-uppercase text-grey-5 q-py-sm'>{{ t('library.dash.pending') }}</q-item-label>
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
                    <q-item-section avatar style='min-width: 28px;'><q-icon :name='o.icon' size='18px' /></q-item-section>
                    <q-item-section>{{ t(o.label) }}</q-item-section>
                    <q-item-section side class='monospace'>{{ pendingCounts[o.value] }}</q-item-section>
                </q-item>
            </q-list>
        </q-btn-dropdown>

        <q-separator vertical dark class='q-mx-sm' style='height: 22px; align-self: center;' />

        <!-- Loaded / Filtered / Status info -->
        <div class='col-auto row items-center no-wrap q-mr-md text-caption text-grey-6' style='gap: var(--space-4);'>
            <span>
                {{ t('qt.loadedFiles') }}
                <span class='monospace text-bold text-grey-4'>{{$1t.quickTag.value.tracks.length}}</span>
            </span>
            <span>
                {{ t('qt.filtered') }}
                <span class='monospace text-bold text-grey-4'>{{tracks.length}}</span>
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

        <q-separator vertical dark class='q-mr-sm' style='height: 22px; align-self: center;' />
        <q-btn
            flat dense round size='sm'
            icon='mdi-content-save-check-outline'
            :color='$1t.settings.value.quickTag.autosave ? "primary" : "grey-6"'
            class='col-auto'
            @click='$1t.settings.value.quickTag.autosave = !$1t.settings.value.quickTag.autosave; $1t.saveSettings(false)'
        >
            <q-tooltip>{{ t('settings.gen.autosave') }}</q-tooltip>
        </q-btn>
    </div>

    <!-- Grouped column filters -->
    <div v-if='showFilterBuilder' class='q-mx-md q-mb-sm q-pa-sm bg-dark rounded-borders qt-filter-builder' style='border: 1px solid rgba(255,255,255,0.12);'>
        <div class='row items-center justify-between q-mb-xs'>
            <div class='row items-center q-gutter-xs'>
                <span class='text-caption text-bold text-primary text-uppercase'>{{ t('qt.filter.title') }}</span>
                <q-btn-toggle
                    v-if='filterGroups.length > 1'
                    v-model='groupCombinator'
                    dense
                    no-caps
                    unelevated
                    size='xs'
                    toggle-color='primary'
                    toggle-text-color='black'
                    color='grey-9'
                    text-color='grey-4'
                    :options='[{ label: t("qt.filter.matchAny"), value: "or" }, { label: t("qt.filter.matchAll"), value: "and" }]'
                    @update:model-value='filterTracks()'
                />
            </div>
            <div class='row items-center q-gutter-xs'>
                <q-btn dense flat size='xs' color='primary' icon='mdi-plus' :label='t("qt.filter.addGroup")' @click='addFilterGroup()' />
                <q-btn v-if='filterGroups.length > 0' dense flat size='xs' color='grey-5' icon='mdi-close' :label='t("qt.filter.clear")' @click='clearFilterGroups()' />
            </div>
        </div>

        <div v-for='(group, gi) in filterGroups' :key='gi' class='q-pa-xs q-mb-xs bg-darker rounded-borders' style='border: 1px solid rgba(255,255,255,0.08);'>
            <div class='row items-center justify-between q-mb-xs q-px-xs'>
                <div class='row items-center q-gutter-xs'>
                    <span class='text-caption text-grey-5'>{{ t('qt.filter.group', { n: gi + 1 }) }}</span>
                    <q-btn-toggle
                        v-if='group.rules.length > 1'
                        v-model='group.match'
                        dense
                        no-caps
                        unelevated
                        size='xs'
                        toggle-color='primary'
                        toggle-text-color='black'
                        color='grey-9'
                        text-color='grey-4'
                        :options='[{ label: t("qt.filter.all"), value: "and" }, { label: t("qt.filter.any"), value: "or" }]'
                        @update:model-value='filterTracks()'
                    />
                </div>
                <div class='row items-center q-gutter-xs'>
                    <q-btn dense flat size='xs' color='primary' icon='mdi-plus' :label='t("qt.filter.rule")' @click='addFilterRule(gi)' />
                    <q-btn dense flat round size='xs' color='red-4' icon='mdi-delete-outline' @click='removeFilterGroup(gi)' />
                </div>
            </div>

            <div v-for='(rule, ri) in group.rules' :key='ri' class='row items-center q-gutter-xs q-mb-xs q-px-xs no-wrap'>
                <q-select
                    dense
                    filled
                    emit-value
                    map-options
                    v-model='rule.column'
                    :options='filterColumnOptions'
                    style='min-width: 150px;'
                    @update:model-value='filterTracks()'
                />
                <q-select
                    dense
                    filled
                    emit-value
                    map-options
                    v-model='rule.op'
                    :options='FILTER_OPERATORS'
                    style='min-width: 135px;'
                    @update:model-value='filterTracks()'
                />
                <q-input
                    v-if='rule.op !== "empty" && rule.op !== "not_empty"'
                    dense
                    filled
                    v-model='rule.value'
                    :placeholder='rule.op === "between" ? "min - max (e.g. 120 - 130)" : "Value..."'
                    class='col'
                    @update:model-value='filterTracks()'
                />
                <q-btn dense flat round size='xs' color='grey-5' icon='mdi-close' @click='removeFilterRule(gi, ri)' />
            </div>
        </div>
    </div>

    <!-- Active folder streaming load progress bars -->
    <div v-if='$1t.quickTag.value.loadJobs.length > 0 || libState.scanning' class='q-mx-md q-mb-xs qt-fixed-section q-gutter-y-xs'>
        <div
            v-if='libState.scanning'
            class='row items-center justify-between q-gutter-x-sm q-px-sm q-py-xs rounded-borders'
            style='background: rgba(0, 210, 191, 0.08); border: 1px solid rgba(0, 210, 191, 0.3);'
        >
            <div class='col' style='min-width: 0;'>
                <div class='row items-center justify-between text-caption text-grey-3 q-mb-xs no-wrap'>
                    <div class='row items-center no-wrap ellipsis' style='min-width: 0;'>
                        <q-spinner-dots size='14px' color='primary' class='q-mr-xs' style='flex-shrink: 0;' />
                        <span class='text-weight-bold text-primary q-mr-xs'>{{ t("nav.library") }}:</span>
                        <span class='text-weight-medium text-grey-2 ellipsis'>{{ (libState.scanProgress.currentSubdir || libState.scanProgress.folder).split(/[\\/]/).filter(Boolean).pop() }}</span>
                        <span class='q-ml-xs text-primary'>
                            · {{ libState.scanProgress.stage === 'scanning' ? t('scan.step1Finding') : t('scan.step2', { i: libState.scanProgress.folderIndex, n: libState.scanProgress.totalFolders }) }}
                        </span>
                    </div>
                    <span class='monospace text-primary q-ml-sm' style='flex-shrink: 0;'>
                        <template v-if='libState.scanProgress.stage === "scanning"'>{{ t('scan.foldersTracks', { dirs: libState.scanProgress.dirsScanned, total: libState.scanProgress.total }) }}</template>
                        <template v-else>{{ libState.scanProgress.loaded }} / {{ libState.scanProgress.total }}</template>
                    </span>
                </div>
                <q-linear-progress
                    :indeterminate='libState.scanProgress.stage === "scanning"'
                    :value='libState.scanProgress.total > 0 ? libState.scanProgress.loaded / libState.scanProgress.total : 0'
                    color='primary'
                    size='4px'
                    rounded
                />
            </div>
            <q-btn dense flat no-caps size='sm' color='red' icon='mdi-close' :label='t("common.cancel")' @click='cancelLibraryScan()' />
        </div>
        <div
            v-for='job in $1t.quickTag.value.loadJobs'
            :key='job.jobId'
            class='row items-center justify-between q-gutter-x-sm q-px-sm q-py-xs rounded-borders'
            style='background: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.06);'
        >
            <div class='col' style='min-width: 0;'>
                <div class='row items-center justify-between text-caption text-grey-4 q-mb-xs no-wrap'>
                    <div class='row items-center no-wrap ellipsis' style='min-width: 0;'>
                        <q-spinner-dots v-if='job.scanning' size='14px' color='primary' class='q-mr-xs' style='flex-shrink: 0;' />
                        <q-icon v-else name='mdi-folder-outline' size='14px' class='q-mr-xs text-primary' />
                        <span class='text-weight-medium text-grey-2 ellipsis'>{{ job.folderName }}</span>
                        <span v-if='job.scanning' class='q-ml-xs text-primary text-weight-medium'>
                            · {{ job.loaded > 0 ? t('qt.scanningNewFolders') : t('qt.scanningFolder') }}
                        </span>
                        <span v-else-if='job.path !== $1t.settings.value.path && job.path !== $1t.quickTag.value.loadedPath' class='q-ml-xs text-grey-6'>({{ t('qt.background') }})</span>
                        <span v-if='job.paused' class='q-ml-xs text-amber-5'>· {{ t('qt.loadingPaused') }}</span>
                    </div>
                    <span class='monospace text-primary q-ml-sm' style='flex-shrink: 0;' v-if='!job.scanning || job.loaded > 0'>
                        <template v-if='job.scanning'>{{ job.loaded }}</template>
                        <template v-else>
                            {{ job.loaded }} / {{ job.total }}
                            <span v-if='job.total > 0'>
                                ({{ Math.round((job.loaded / job.total) * 100) }}%)
                            </span>
                        </template>
                    </span>
                </div>
                <q-linear-progress
                    :indeterminate='!!job.scanning'
                    :value='job.total > 0 ? job.loaded / job.total : 0'
                    :color='job.paused ? "amber-5" : "primary"'
                    size='4px'
                    rounded
                />
            </div>
            <div class='row items-center no-wrap q-gutter-x-xs' v-if='!job.scanning'>
                <q-btn
                    dense
                    flat
                    no-caps
                    size='sm'
                    :color='job.paused ? "primary" : "amber-5"'
                    :icon='job.paused ? "mdi-play" : "mdi-pause"'
                    :label='job.paused ? t("qt.resume") : t("qt.pause")'
                    @click='toggleQuickTagLoadPause(job.jobId)'
                />
                <q-btn
                    dense
                    flat
                    no-caps
                    size='sm'
                    color='red'
                    icon='mdi-close'
                    :label='t("common.cancel")'
                    @click='cancelQuickTagLoad(job.jobId)'
                />
            </div>
        </div>
    </div>

    <!-- Track Actions (left) + Tools (right), wraps cleanly on smaller screens -->
    <div class='row items-center justify-start wrap q-mx-md q-mb-xs qt-fixed-section' style='gap: var(--space-3);'>
        <!-- Selected track actions (left, icon-only with tooltips) -->
        <div class='qt-batch-bar row items-center no-wrap q-px-xs q-py-xs' style='gap: var(--space-1);'>
            <q-btn dense flat round size='sm' color='grey-4' icon='mdi-pencil' :disable='!selectedTrackPath' @click='selectedTrackPath && onEditTags(selectedTrackPath)'>
                <q-tooltip>{{ t('qt.ctx.editTags') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='sm' color='grey-4' icon='mdi-content-cut' :disable='!selectedTrackPath || !$1t.editProjectId.value' @click='selectedTrackPath && openInEdit(selectedTrackPath)'>
                <q-tooltip>{{ !$1t.editProjectId.value ? t('qt.openEditFirst') : t('qt.ctx.openEdit') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='sm' color='grey-4' icon='mdi-waveform' :disable='!selectedTrackPath' @click='selectedTrackPath && onSpectrogram(selectedTrackPath)'>
                <q-tooltip>{{ t('qt.ctx.spectrogram') }}</q-tooltip>
            </q-btn>
            <q-btn dense flat round size='sm' color='primary' icon='mdi-creation' :disable='!selectedTrackPath' @click='selectedTrackPath && openSimilarDialog(selectedTrackPath)'>
                <q-tooltip>{{ t('qt.ctx.showSimilar') }}</q-tooltip>
            </q-btn>
        </div>

        <!-- Batch Tools (right) -->
        <div class='qt-batch-bar row items-center wrap q-px-sm q-py-xs' style='gap: var(--space-2);'>
            <div class='row items-center no-wrap text-caption text-grey-3 text-weight-bold' style='font-size: var(--fs-xs);'>
                <q-icon name='mdi-layers-triple-outline' size='14px' class='q-mr-xs' />
                <span>({{ toolsTargetPaths.length }})</span>
            </div>
            <q-checkbox dense size='xs' v-model='toolsBatch' :label='t("qt.batch")' color='primary' class='text-caption text-grey-3' style='font-size: var(--fs-xs);' />
            <q-separator vertical dark class='q-mx-xs' />
            <q-btn
                dense
                outline
                no-caps
                size='sm'
                color='grey-4'
                icon='mdi-toolbox-outline'
                icon-right='mdi-menu-down'
                class='q-px-xs'
                :disable='toolsTargetPaths.length === 0 || $1t.lock.value.locked'
            >
                <q-tooltip>{{ t('qt.batchActions') }} ({{ toolsTargetPaths.length }})</q-tooltip>
                <q-menu anchor='bottom left' self='top left' class='bg-darker'>
                    <q-list dense style='min-width: 210px;'>
                        <q-item v-for='tool in batchTools' :key='tool.label' clickable v-close-popup @click='tool.run'>
                            <q-item-section avatar style='min-width: 28px;'>
                                <q-icon :name='tool.icon' size='xs' />
                            </q-item-section>
                            <q-item-section>
                                <q-item-label>{{ tool.label }}</q-item-label>
                                <q-item-label caption class='text-grey-6'>{{ tool.desc }}</q-item-label>
                            </q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </q-btn>
            <q-btn
                dense
                outline
                no-caps
                size='sm'
                color='primary'
                icon='mdi-playlist-plus'
                class='q-px-xs text-weight-bold'
                style='font-size: var(--fs-xs);'
                :label='t("playlists.addToPlaylist")'
                :disable='toolsTargetPaths.length === 0 || $1t.lock.value.locked'
            >
                <q-tooltip>{{ t('playlists.addToPlaylist') }} ({{ toolsTargetPaths.length }})</q-tooltip>
                <PlaylistAddMenu anchor="bottom left" self="top left" :close-depth="1" @select='(pid) => $1t.playlists.addTracks(pid, toolsTargetPaths)' />
            </q-btn>
        </div>
    </div>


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
                    <div v-for='failed in $1t.quickTag.value.failed' class='q-my-sm'>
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
    <q-dialog v-model='spectrogramDialog'>
        <q-card style='min-width: 780px; max-width: 92vw;'>
            <q-card-section class='row items-center justify-between q-pb-sm'>
                <div>
                    <div class='text-subtitle2 text-bold text-primary'>{{ t('qt.spectrogram.title') }}</div>
                    <div class='text-caption text-grey-5 monospace'>{{ spectrogramPath }}</div>
                </div>
                <q-btn-toggle
                    v-model='spectrogramScale'
                    dense
                    no-caps
                    unelevated
                    toggle-color='primary'
                    text-color='grey-4'
                    toggle-text-color='black'
                    :options='[
                        { label: t("qt.spec.linear"), value: "lin" },
                        { label: t("qt.spec.log"), value: "log" }
                    ]'
                />
            </q-card-section>
            <q-card-section class='q-pt-xs text-center'>
                <div v-if='spectrogramLoading' class='q-py-xl'>
                    <q-spinner color='primary' size='40px' />
                    <div class='text-caption text-grey-5 q-mt-sm'>{{ t('qt.spec.generating') }}</div>
                </div>
                <div v-if='spectrogramError' class='text-red text-body2 q-py-lg'>
                    {{ spectrogramError }}
                </div>
                <img
                    v-if='spectrogramUrl && !spectrogramError'
                    v-show='!spectrogramLoading'
                    :src='spectrogramUrl'
                    style='max-width: 100%; border-radius: var(--radius-sm);'
                    @load='spectrogramLoading = false'
                    @error='spectrogramLoading = false; spectrogramError = "Failed to generate spectrogram (ensure ffmpeg is installed)."'
                />
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn flat color='primary' :label="t('common.close')" v-close-popup />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Auto Tag profile picker dialog -->
    <q-dialog v-model='autoTagDialog' :persistent='autoTagRunning'>
        <q-card style='min-width: 440px;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>AUTO TAG</div>
                <div class='text-caption text-grey-5'>
                    {{ autoTagCustomPaths?.length === 1 ? autoTagCustomPaths[0].split(/[\\/]/).pop() : t('qt.atModal.desc', { count: autoTagCustomPaths ? autoTagCustomPaths.length : tracks.length }) }}
                </div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <q-select
                    filled
                    dense
                    v-model='selectedAutoTagProfile'
                    :options='autoTagProfiles'
                    :label="t('qt.atModal.profile')"
                    :disable='autoTagRunning'
                    popup-content-class='no-shadow'
                    @update:model-value='onSelectAutoTagProfile'
                />
                <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                    <div class='text-grey-4'>
                        <span class='text-grey-6'>{{ t('qt.atModal.platforms') }}</span>
                        <span v-if='$1t.config.value.platforms.length > 0' class='text-white q-ml-xs'>
                            {{ $1t.config.value.platforms.join(', ') }}
                        </span>
                        <span v-else class='text-red-4 q-ml-xs'>{{ t('qt.atModal.none') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>Shazam:</span>
                        <span class='text-white q-ml-xs'>
                            {{ $1t.config.value.enableShazam ? ($1t.config.value.forceShazam ? t('qt.modal.force') : t('qt.modal.fallback')) : t('common.off') }}
                        </span>
                        <span class='text-grey-6 q-ml-md'>{{ t('field.tags') }}:</span>
                        <span class='text-white q-ml-xs'>{{ t('qt.atModal.selected', { count: $1t.config.value.tags.length }) }}</span>
                    </div>
                </div>
                <div v-if='autoTagRunning || autoTagDone' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ autoTagRunning ? t('qt.atModal.tagging') : t('qt.atModal.done') }}</span>
                        <span class='monospace text-primary'>{{ Math.round(($1t.taggerStatus.value.progress || 0) * 100) }}%</span>
                    </div>
                    <q-linear-progress :value='$1t.taggerStatus.value.progress || 0' color='primary' />
                    <div v-if='$1t.taggerStatus.value.statuses.length > 0' class='q-mt-sm column q-gutter-y-xs' style='max-height: 150px; overflow-y: auto;'>
                        <div
                            v-for='(item, idx) in $1t.taggerStatus.value.statuses'
                            :key='"at-st-" + idx'
                            class='row items-center justify-between no-wrap text-caption'
                            style='gap: var(--space-3);'
                        >
                            <span class='col ellipsis text-grey-3'>
                                {{ item[0]?.status?.path?.split(/[\\/]/).pop() }}
                            </span>
                            <div class='row items-center no-wrap' style='gap: var(--space-3);'>
                                <span
                                    v-for='(st, si) in item'
                                    :key='"at-p-" + si'
                                    class='row items-center no-wrap'
                                    style='gap: var(--space-2);'
                                >
                                    <span class='text-weight-bold' :class='st.status.status === "ok" ? "text-positive" : (st.status.status === "skipped" ? "text-grey-5" : "text-red-4")'>
                                        {{ st.platform === 'junodownload' ? 'JUNO' : st.platform.toUpperCase() }}
                                    </span>
                                    <q-badge v-if='st.status.usedShazam' color='blue-8' text-color='white' class='q-px-xs' style='font-size: var(--fs-2xs);'>
                                        Shazam
                                    </q-badge>
                                    <q-icon
                                        size='14px'
                                        :name='st.status.status === "ok" ? "mdi-check-circle" : (st.status.status === "skipped" ? "mdi-skip-next-circle" : "mdi-alert-circle")'
                                        :color='st.status.status === "ok" ? "positive" : (st.status.status === "skipped" ? "grey-5" : "red-4")'
                                    >
                                        <q-tooltip v-if='st.status.status === "ok"'>
                                            {{ Math.round((st.status.accuracy || 0) * 100) }}%
                                        </q-tooltip>
                                        <q-tooltip v-else-if='st.status.message'>
                                            {{ st.status.message }}
                                        </q-tooltip>
                                    </q-icon>
                                </span>
                            </div>
                        </div>
                    </div>
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn v-if='autoTagRunning' flat color='red' :loading='autoTagStopping' :label="t('common.stop')" @click='stopAutoTagFiltered' />
                <q-btn v-else flat color='grey-5' :label="autoTagDone ? t('common.close') : t('common.cancel')" v-close-popup />
                <q-btn
                    v-if='!autoTagRunning'
                    flat
                    color='primary'
                    icon='mdi-play'
                    :label="t('common.start')"
                    :disable='$1t.config.value.platforms.length == 0'
                    @click='startAutoTagFiltered'
                />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Auto Rename profile picker dialog -->
    <q-dialog v-model='autoRenameDialog' :persistent='renaming'>
        <q-card style='min-width: 440px; max-width: 90vw;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>AUTO RENAME</div>
                <div class='text-caption text-grey-5'>
                    {{ autoRenameCustomPaths?.length === 1 ? autoRenameCustomPaths[0].split(/[\\/]/).pop() : t('qt.rnModal.desc', { count: autoRenameCustomPaths ? autoRenameCustomPaths.length : tracks.length }) }}
                </div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <q-select
                    filled
                    dense
                    v-model='selectedRenamerProfile'
                    :options='renamerProfileNames'
                    :label="t('qt.atModal.profile')"
                    :disable='renaming'
                    popup-content-class='no-shadow'
                    @update:model-value='onSelectRenamerProfile'
                />
                <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                    <div class='text-grey-4 ellipsis'>
                        <span class='text-grey-6'>Template:</span>
                        <span class='text-white monospace q-ml-xs'>{{ renameConfig.template }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs ellipsis' v-if='renameConfig.outDir'>
                        <span class='text-grey-6'>{{ t('renamer.outputFolder') }}:</span>
                        <span class='text-white q-ml-xs'>{{ renameConfig.outDir }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('renamer.copyFiles') }}:</span>
                        <span class='text-white q-ml-xs'>{{ renameConfig.copy ? 'ON' : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('renamer.overwrite') }}:</span>
                        <span class='text-white q-ml-xs'>{{ renameConfig.overwrite ? 'ON' : 'OFF' }}</span>
                    </div>
                </div>
                <div v-if='renamePreview.length > 0' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='text-caption text-primary text-bold q-mb-xs'>{{ t('renamer.preview') }}</div>
                    <div v-for='(f, idx) in renamePreview' :key='"rp"+idx' class='text-caption monospace text-grey-4 ellipsis'>
                        {{ f[1] }}
                    </div>
                </div>
                <div v-if='renaming || renameDone' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ renaming ? t('renamer.renaming') : t('renamer.done') }}</span>
                        <span class='monospace text-primary'>{{ renameTotal > 0 ? `${renameDoneCount} / ${renameTotal}` : '...' }}</span>
                    </div>
                    <q-linear-progress :indeterminate='renaming && renameTotal == 0' :value='renameDone ? 1 : (renameTotal > 0 ? renameDoneCount / renameTotal : 0)' color='primary' />
                    <div v-if='renameDone && renameSkipped > 0' class='text-caption text-grey-5 q-mt-xs'>{{ t('qt.tool.skippedCount', { count: renameSkipped }) }}</div>
                </div>
                <div v-if='toolLog.length' class='qt-tool-log q-pa-sm bg-darker rounded-borders'>
                    <div class='text-caption text-warning text-bold q-mb-xs'>{{ t('qt.toolLog.failed', { count: toolLog.length }) }}</div>
                    <div v-for='(e, i) in toolLog.slice(0, 300)' :key='"tl" + i' class='text-caption ellipsis' :title='`${e.path}\n${e.error}`'>
                        <span class='text-grey-3'>{{ e.path.split(/[\\/]/).pop() }}</span>
                        <span class='text-red-4 q-ml-xs'>{{ e.error }}</span>
                    </div>
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn v-if='renaming' flat color='red' :label="t('common.stop')" @click='stopAutoRename' />
                <q-btn v-else flat color='grey-5' :label="renameDone ? t('common.close') : t('common.cancel')" v-close-popup />
                <q-btn
                    v-if='!renaming'
                    flat
                    color='primary'
                    icon='mdi-play'
                    :label="t('common.start')"
                    :disable='!renameConfig.template || !renameConfig.template.trim()'
                    @click='startAutoRenameFiltered'
                />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Loudness profile picker dialog -->
    <q-dialog v-model='loudnessDialog' :persistent='loudnessRunning'>
        <q-card style='min-width: 440px; max-width: 90vw;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>LOUDNESS</div>
                <div class='text-caption text-grey-5'>
                    {{ loudnessCustomPaths?.length === 1 ? loudnessCustomPaths[0].split(/[\\/]/).pop() : t('qt.lnModal.desc', { count: loudnessCustomPaths ? loudnessCustomPaths.length : tracks.length }) }}
                </div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <q-select
                    filled
                    dense
                    v-model='selectedLoudnessProfile'
                    :options='loudnessProfileNames'
                    :label="t('qt.atModal.profile')"
                    :disable='loudnessRunning'
                    popup-content-class='no-shadow'
                    @update:model-value='onSelectLoudnessProfile'
                />
                <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                    <div class='text-grey-4'>
                        <span class='text-grey-6'>{{ t('qt.modal.target') }}:</span>
                        <span class='text-white monospace q-ml-xs'>{{ loudnessConfig.target }} LUFS</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('loudness.gainTitle') }}:</span>
                        <span class='text-white q-ml-xs'>{{ loudnessConfig.mode }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('loudness.dryRun') }}:</span>
                        <span class='text-white q-ml-xs'>{{ loudnessConfig.dryRun ? 'ON' : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('loudness.changeVolTitle') }}:</span>
                        <span class='text-white q-ml-xs'>{{ loudnessConfig.apply }}</span>
                    </div>
                </div>
                <div v-if='loudnessRunning || loudnessDoneCount > 0' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ loudnessRunning ? t('qt.lnModal.processing') : t('qt.lnModal.done') }}</span>
                        <span class='monospace text-primary'>{{ loudnessDoneCount }} / {{ loudnessTotal }}</span>
                    </div>
                    <q-linear-progress :value='loudnessTotal > 0 ? loudnessDoneCount / loudnessTotal : 0' color='primary' />
                </div>
                <div v-if='toolLog.length' class='qt-tool-log q-pa-sm bg-darker rounded-borders'>
                    <div class='text-caption text-warning text-bold q-mb-xs'>{{ t('qt.toolLog.failed', { count: toolLog.length }) }}</div>
                    <div v-for='(e, i) in toolLog.slice(0, 300)' :key='"tl" + i' class='text-caption ellipsis' :title='`${e.path}\n${e.error}`'>
                        <span class='text-grey-3'>{{ e.path.split(/[\\/]/).pop() }}</span>
                        <span class='text-red-4 q-ml-xs'>{{ e.error }}</span>
                    </div>
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn v-if='loudnessRunning' flat color='red' :loading='loudnessStopping' :label="t('common.stop')" @click='stopLoudnessFiltered' />
                <q-btn v-else flat color='grey-5' :label="t('common.close')" v-close-popup />
                <q-btn
                    v-if='!loudnessRunning'
                    flat
                    color='primary'
                    :icon='loudnessConfig.dryRun ? "mdi-waveform" : (loudnessConfig.apply != "none" ? "mdi-volume-high" : "mdi-play")'
                    :label='loudnessConfig.dryRun ? t("loudness.analyze") : (loudnessConfig.apply != "none" ? t("loudness.startChange") : t("common.start"))'
                    @click='startLoudnessFiltered'
                />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Analyzer profile picker dialog -->
    <q-dialog v-model='analyzerDialog' :persistent='analyzing'>
        <q-card style='min-width: 440px; max-width: 90vw;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>{{ t('nav.analyzer').toUpperCase() }}</div>
                <div class='text-caption text-grey-5'>
                    {{ analyzerCustomPaths?.length === 1 ? analyzerCustomPaths[0].split(/[\\/]/).pop() : t('qt.anModal.desc', { count: analyzerCustomPaths ? analyzerCustomPaths.length : tracks.length }) }}
                </div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <q-select
                    filled
                    dense
                    v-model='selectedAnalyzerProfile'
                    :options='analyzerProfileNames'
                    :label="t('qt.atModal.profile')"
                    :disable='analyzing'
                    popup-content-class='no-shadow'
                    @update:model-value='onSelectAnalyzerProfile'
                />
                <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                    <div class='text-grey-4'>
                        <span class='text-grey-6'>BPM:</span>
                        <span class='text-white q-ml-xs'>{{ analyzerConfig.analyzeBpm ? (analyzerConfig.overwriteBpm ? t('qt.modal.overwrite') : t('common.on')) : t('common.off') }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('field.key') }}:</span>
                        <span class='text-white q-ml-xs'>{{ analyzerConfig.analyzeKey ? `${analyzerConfig.keyFormat.toUpperCase()}${analyzerConfig.overwriteKey ? t('qt.modal.overwriteSuffix') : ''}` : t('common.off') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('analyzer.dryRun') }}:</span>
                        <span class='text-white q-ml-xs'>{{ analyzerConfig.dryRun ? t('common.on') : t('common.off') }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('analyzer.similarityShort') }}:</span>
                        <span class='text-primary q-ml-xs'>{{ analyzerConfig.analyzeSimilarity ? (analyzerConfig.useDiscogsEffnet ? 'Discogs-EffNet' : t('qt.modal.spectral')) : t('common.off') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('field.genre') }}:</span>
                        <span class='text-cyan-4 q-ml-xs'>{{ analyzerConfig.saveGenreFromModel ? (analyzerConfig.overwriteGenre ? t('qt.modal.modelOverwrite') : t('qt.modal.model')) : t('common.off') }}</span>
                    </div>
                </div>
                <div v-if='analyzing || analyzerDoneCount > 0' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ analyzing ? t('analyzer.analyzing') : t('analyzer.done') }}</span>
                        <span class='monospace text-primary'>{{ analyzerDoneCount }} / {{ analyzerTotal }}</span>
                    </div>
                    <q-linear-progress :value='analyzerTotal > 0 ? analyzerDoneCount / analyzerTotal : 0' color='primary' />
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn v-if='analyzing' flat color='red' :loading='analyzerStopping' :label="t('common.stop')" @click='stopAnalyzerFiltered' />
                <q-btn v-else flat color='grey-5' :label="t('common.close')" v-close-popup />
                <q-btn
                    v-if='!analyzing'
                    flat
                    color='primary'
                    icon='mdi-sine-wave'
                    :label="t('common.start')"
                    :disable='!analyzerConfig.analyzeBpm && !analyzerConfig.analyzeKey && !analyzerConfig.analyzeSimilarity'
                    @click='startAnalyzerFiltered'
                />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Batch Repair modal -->
    <q-dialog v-model='repairDialog' :persistent='repairState.running'>
        <q-card style='min-width: 460px; max-width: 90vw;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>{{ t('repair.title').toUpperCase() }}</div>
                <div class='text-caption text-grey-5'>
                    {{ repairCustomPaths?.length === 1 ? repairCustomPaths[0].split(/[\\/]/).pop() : t('qt.rpModal.desc', { count: repairCustomPaths ? repairCustomPaths.length : tracks.length }) }}
                </div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <div v-if='repairState.started' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ repairState.running ? (repairState.lastDryRun ? t('repair.scanning') : t('repair.fixing')) : t('repair.done') }}</span>
                        <span class='monospace text-primary'>{{ repairProcessed }} / {{ repairState.total }}</span>
                    </div>
                    <q-linear-progress :value='repairState.total > 0 ? repairProcessed / repairState.total : 0' color='primary' />
                    <div class='row items-center q-gutter-x-md text-caption text-grey-5 q-mt-xs'>
                        <span>OK: <b class='monospace text-grey-3'>{{ repairState.okCount }}</b></span>
                        <span>{{ t('repair.issuesLabel') }}: <b class='monospace text-amber-4'>{{ repairState.needsFixCount }}</b></span>
                        <span>{{ t('repair.fixedLabel') }}: <b class='monospace text-positive'>{{ repairState.fixedCount }}</b></span>
                        <span>{{ t('loudness.failed') }}: <b class='monospace text-red'>{{ repairState.failedCount }}</b></span>
                    </div>
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn v-if='repairState.running' flat color='red' :loading='repairState.stopping' :label="t('common.stop')" @click='stopRepairFiltered' />
                <template v-else>
                    <q-btn flat color='grey-5' :label="t('common.close')" v-close-popup />
                    <q-btn flat color='grey-3' icon='mdi-magnify-scan' :label="t('repair.scan')" @click='startRepairFiltered(true)' />
                    <q-btn flat color='primary' icon='mdi-auto-fix' :label="t('repair.scanAndFix')" @click='startRepairFiltered(false)' />
                </template>
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Batch Converter profile picker dialog -->
    <q-dialog v-model='batchConvertDialog' :persistent='batchConverting'>
        <q-card style='min-width: 440px; max-width: 90vw;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>{{ t('nav.converter').toUpperCase() }}</div>
                <div class='text-caption text-grey-5'>
                    {{ t('qt.cvModal.desc', { count: batchConvertCustomPaths ? batchConvertCustomPaths.length : tracks.length }) }}
                </div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <q-select
                    filled
                    dense
                    v-model='selectedConverterProfile'
                    :options='converterProfileNames'
                    :label="t('qt.atModal.profile')"
                    :disable='batchConverting'
                    popup-content-class='no-shadow'
                    @update:model-value='onSelectConverterProfile'
                />
                <div class='q-pa-sm bg-darker rounded-borders text-caption'>
                    <div class='text-grey-4'>
                        <span class='text-grey-6'>{{ t('qt.convert.format') }}:</span>
                        <span class='text-white text-bold q-ml-xs'>{{ batchConvertConfig.format }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('converter.sampleRate') }}:</span>
                        <span class='text-white q-ml-xs'>{{ batchConvertConfig.sampleRate ? `${batchConvertConfig.sampleRate} Hz` : t('converter.original') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs ellipsis' v-if='batchConvertConfig.outDir'>
                        <span class='text-grey-6'>{{ t('renamer.outputFolder') }}:</span>
                        <span class='text-white q-ml-xs'>{{ batchConvertConfig.outDir }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('converter.copyTags') }}:</span>
                        <span class='text-white q-ml-xs'>{{ batchConvertConfig.copyTags ? 'ON' : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('converter.originalActionTitle') }}:</span>
                        <span class='text-white q-ml-xs'>{{ batchConvertConfig.originalAction }}</span>
                    </div>
                </div>
                <div v-if='batchConverting || batchConvertDoneCount > 0' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ batchConverting ? t('converter.converting') : t('converter.done') }}</span>
                        <span class='monospace text-primary'>{{ batchConvertDoneCount }} / {{ batchConvertTotal }}</span>
                    </div>
                    <q-linear-progress :value='batchConvertTotal > 0 ? batchConvertDoneCount / batchConvertTotal : 0' color='primary' />
                </div>
                <div v-if='toolLog.length' class='qt-tool-log q-pa-sm bg-darker rounded-borders'>
                    <div class='text-caption text-warning text-bold q-mb-xs'>{{ t('qt.toolLog.failed', { count: toolLog.length }) }}</div>
                    <div v-for='(e, i) in toolLog.slice(0, 300)' :key='"tl" + i' class='text-caption ellipsis' :title='`${e.path}\n${e.error}`'>
                        <span class='text-grey-3'>{{ e.path.split(/[\\/]/).pop() }}</span>
                        <span class='text-red-4 q-ml-xs'>{{ e.error }}</span>
                    </div>
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn v-if='batchConverting' flat color='red' :label="t('common.stop')" @click='stopBatchConvert' />
                <q-btn v-else flat color='grey-5' :label="t('common.close')" v-close-popup />
                <q-btn
                    v-if='!batchConverting'
                    flat
                    color='primary'
                    icon='mdi-swap-horizontal'
                    :label="t('qt.convert.convert')"
                    @click='startBatchConvert'
                />
            </q-card-actions>
        </q-card>
    </q-dialog>

    <!-- Convert format dialog -->
    <q-dialog v-model='convertDialog' :persistent='converting'>
        <q-card style='min-width: 440px;'>
            <q-card-section class='q-pb-sm'>
                <div class='text-subtitle2 text-bold text-primary'>{{ t('qt.convert.title') }}</div>
                <div class='text-caption text-grey-5 monospace' style='word-break: break-all;'>{{ convertPath }}</div>
            </q-card-section>
            <q-card-section class='q-gutter-sm'>
                <q-select
                    filled
                    dense
                    v-model='convertFormat'
                    :options='CONVERT_FORMATS'
                    emit-value
                    map-options
                    :label="t('qt.convert.format')"
                    :disable='converting'
                />
                <q-checkbox
                    v-model='convertDeleteOriginal'
                    :label="t('qt.convert.deleteOriginal')"
                    :disable='converting'
                />
                <div v-if='converting || convertDone' class='q-pa-sm bg-darker rounded-borders'>
                    <div class='row items-center justify-between text-caption q-mb-xs'>
                        <span class='text-grey-4'>{{ converting ? t('converter.converting') : t('converter.done') }}</span>
                        <span class='monospace text-primary'>{{ convertDone ? '100%' : '...' }}</span>
                    </div>
                    <q-linear-progress :indeterminate='converting' :value='convertDone ? 1 : 0' color='primary' />
                </div>
            </q-card-section>
            <q-card-actions align='right'>
                <q-btn flat color='grey-5' :label="convertDone ? t('common.close') : t('common.cancel')" :disable='converting' v-close-popup />
                <q-btn v-if='!converting' flat color='primary' :label="t('qt.convert.convert')" @click='startConvert' />
            </q-card-actions>
        </q-card>
    </q-dialog>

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
import { scroll, useQuasar } from 'quasar';
import { Ref, computed, onBeforeUnmount, onMounted, onUnmounted, ref, watch } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger.js';
import { events } from '../scripts/events';
import { cancelLibraryScan, libraryState as libState, type LibraryQuickFilter } from '../scripts/library';
import { useI18n, fieldLabel, opLabel, backendError } from '../scripts/i18n';
import { CustomTagInfo, QTTrack } from '../scripts/quicktag.js';
import { columnValue, columnVar, getColumnFilterValue, getFilterableColumns, getTagColumn } from '../scripts/qtcolumns';
import { Playlist, httpUrl } from '../scripts/utils';
import type { RenameOutcome, UIPlaylist } from '../generated/protocol';

import ManualTag from '../components/ManualTag.vue';
import TagEditorDialog from '../components/TagEditorDialog.vue';
import QuickTagTileThin from '../components/QuickTagTileThin.vue';
import QuickTagListHeader from '../components/QuickTagListHeader.vue';
import { analyzedPaths, libraryState, loadAnalyzedPaths, recentlyAnalyzedPaths, registerLibraryEvents } from '../scripts/library';
import { repairState, resetRepairRun } from '../scripts/repair';
import QuickTagContextMenu from '../components/QuickTagContextMenu.vue';
import PlaylistAddMenu from '../components/PlaylistAddMenu.vue';
import SimilarTracksDialog from '../components/SimilarTracksDialog.vue';

const { setVerticalScrollPosition } = scroll;

const $1t = get1t();
const $q = useQuasar();
const router = useRouter();
const { t } = useI18n();
const toolsBatch = ref(false);
// Batch tools shown in the single Tools dropdown of the batch bar
const batchTools = computed(() => {
    const n = toolsTargetPaths.value.length;
    return [
        { label: 'Auto Tag', icon: 'mdi-tag-multiple', desc: t('qt.tool.autoTagDesc', { n }), run: () => runToolAutoTag() },
        { label: 'Auto Rename', icon: 'mdi-file-edit-outline', desc: t('qt.tool.renameDesc', { n }), run: () => openAutoRenameDialog(toolsTargetPaths.value) },
        { label: 'Loudness', icon: 'mdi-volume-high', desc: t('qt.tool.loudnessDesc', { n }), run: () => openLoudnessDialog(toolsTargetPaths.value) },
        { label: t('nav.converter'), icon: 'mdi-swap-horizontal', desc: n === 1 ? t('qt.convert.title') : t('qt.cvModal.desc', { count: n }), run: () => runToolConvert() },
        { label: t('nav.analyzer'), icon: 'mdi-sine-wave', desc: t('qt.anModal.desc', { count: n }), run: () => openAnalyzerDialog(toolsTargetPaths.value) },
        { label: t('nav.repair'), icon: 'mdi-auto-fix', desc: t('qt.rpModal.desc', { count: n }), run: () => openRepairDialog(toolsTargetPaths.value) },
    ];
});
const analyzedPathSet = computed(() => {
    const s = new Set<string>();
    for (const p of analyzedPaths) {
        s.add(p);
    }
    for (const tr of libraryState.tracks) {
        if (tr.analyzed) s.add(tr.path);
    }
    for (const p of recentlyAnalyzedPaths) {
        s.add(p);
    }
    return s;
});

// "To do" filter, shared with the Library dashboard cards (duplicates is only opened from there)
const PENDING_OPTIONS: { value: LibraryQuickFilter; label: string; icon: string }[] = [
    { value: 'notAnalyzed', label: 'library.dash.notAnalyzed', icon: 'mdi-sine-wave' },
    { value: 'noGenre', label: 'library.dash.noGenre', icon: 'mdi-tag-off-outline' },
    { value: 'noBpm', label: 'library.dash.noBpm', icon: 'mdi-metronome' },
    { value: 'noKey', label: 'library.dash.noKey', icon: 'mdi-music-clef-treble' },
];
const isLibraryLoaded = computed(() => $1t.quickTag.value.loadedPath === '__library__');
const pendingFilter = computed<LibraryQuickFilter | null>(() => {
    const f = $1t.quickTag.value.pendingFilter as LibraryQuickFilter | null;
    // Duplicates is a library load: it no longer applies once another source is loaded
    if (f === 'duplicates' && !isLibraryLoaded.value) return null;
    return f;
});

function matchesPending(tr: QTTrack, f: LibraryQuickFilter, analyzed: Set<string>): boolean {
    switch (f) {
        case 'notAnalyzed': return !analyzed.has(tr.path);
        case 'noGenre': return !(tr.genres ?? []).some(g => g.trim());
        case 'noBpm': return !(tr.bpm != null && tr.bpm > 0);
        case 'noKey': return !(tr.key ?? '').trim();
        default: return true;
    }
}

// Only evaluated while the dropdown is open
const pendingCounts = computed(() => {
    const analyzed = analyzedPathSet.value;
    const out: Record<string, number> = { notAnalyzed: 0, noGenre: 0, noBpm: 0, noKey: 0 };
    for (const tr of $1t.quickTag.value.tracks) {
        if (matchesPending(tr, 'notAnalyzed', analyzed)) out.notAnalyzed++;
        if (matchesPending(tr, 'noGenre', analyzed)) out.noGenre++;
        if (matchesPending(tr, 'noBpm', analyzed)) out.noBpm++;
        if (matchesPending(tr, 'noKey', analyzed)) out.noKey++;
    }
    return out;
});

function setPendingFilter(f: LibraryQuickFilter | null) {
    // The duplicates list (opened from the Library dashboard) is left by loading the whole library
    const wasDuplicates = pendingFilter.value === 'duplicates';
    $1t.quickTag.value.pendingFilter = f;
    if (wasDuplicates) $1t.loadLibraryTracksInQuickTag(f);
    else filterTracks();
}

watch(() => $1t.quickTag.value.pendingFilter, () => filterTracks(true));
watch(analyzedPathSet, () => {
    if (pendingFilter.value === 'notAnalyzed') filterTracks(true);
});

const isPlaylistLoaded = computed(() => ($1t.quickTag.value.loadedPath || '').startsWith('__playlist__:'));
const isSpecialCollection = computed(() => isPlaylistLoaded.value || $1t.quickTag.value.loadedPath === '__saved__' || $1t.quickTag.value.loadedPath === '__library__');
const activePlaylistNode = computed(() => {
    const lp = $1t.quickTag.value.loadedPath || '';
    if (!lp.startsWith('__playlist__:')) return null;
    const pid = lp.slice('__playlist__:'.length);
    return $1t.playlistState.value.nodes.find(n => n.nodeId === pid) || null;
});
const canReorderPlaylist = computed(() => activePlaylistNode.value?.kind === 'playlist' && !(filter.value || '').trim() && !sortOption.value);

watch(() => $1t.quickTag.value.loadedPath, (lp) => {
    if ((lp || '').startsWith('__playlist__:')) {
        sortOption.value = '';
    }
});

let suppressNextTrackClick = false;
const plTrackDrag = ref<{
    active: boolean;
    fromIdx: number;
    name: string;
    x: number;
    y: number;
    overIdx: number | null;
    position: 'before' | 'after' | null;
}>({ active: false, fromIdx: -1, name: '', x: 0, y: 0, overIdx: null, position: null });

function onTrackRowClick(item: QTTrack, e: MouseEvent) {
    if (suppressNextTrackClick) return;
    trackClick(item, e);
}

function onPlaylistTrackMouseDown(idx: number, track: QTTrack, e: MouseEvent) {
    if (e.button !== 0 || !canReorderPlaylist.value) return;
    if ((e.target as HTMLElement)?.closest('button, .q-btn, .q-chip, .q-rating')) return;
    const startX = e.clientX;
    const startY = e.clientY;
    const label = track.title || track.path.split(/[\\/]/).pop() || '';
    plTrackDrag.value = { active: false, fromIdx: idx, name: label, x: startX, y: startY, overIdx: null, position: null };

    const onMove = (ev: MouseEvent) => {
        if (!plTrackDrag.value.active) {
            if (Math.hypot(ev.clientX - startX, ev.clientY - startY) < 6) return;
            plTrackDrag.value.active = true;
        }
        plTrackDrag.value.x = ev.clientX;
        plTrackDrag.value.y = ev.clientY;
        const rowEl = document.elementFromPoint(ev.clientX, ev.clientY)?.closest('[data-qt-pl-idx]') as HTMLElement | null;
        if (!rowEl || rowEl.dataset.qtPlIdx === undefined) {
            plTrackDrag.value.overIdx = null;
            plTrackDrag.value.position = null;
            return;
        }
        const overIdx = Number(rowEl.dataset.qtPlIdx);
        if (Number.isNaN(overIdx) || overIdx === idx) {
            plTrackDrag.value.overIdx = null;
            plTrackDrag.value.position = null;
            return;
        }
        const rect = rowEl.getBoundingClientRect();
        plTrackDrag.value.overIdx = overIdx;
        plTrackDrag.value.position = (ev.clientY - rect.top) < rect.height * 0.5 ? 'before' : 'after';
    };

    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        if (plTrackDrag.value.active) {
            suppressNextTrackClick = true;
            setTimeout(() => { suppressNextTrackClick = false; }, 60);
            if (plTrackDrag.value.overIdx !== null && activePlaylistNode.value) {
                const list = [...$1t.quickTag.value.tracks];
                const [moved] = list.splice(idx, 1);
                let insertAt = plTrackDrag.value.overIdx;
                if (idx < insertAt) insertAt -= 1;
                if (plTrackDrag.value.position === 'after') insertAt += 1;
                insertAt = Math.max(0, Math.min(list.length, insertAt));
                list.splice(insertAt, 0, moved);
                $1t.quickTag.value.tracks = list;
                filterTracks();

                const itemByPath = new Map($1t.playlistState.value.tracks.map(t => [t.path, t.itemId]));
                const orderedIds = list.map(t => itemByPath.get(t.path)).filter((id): id is string => !!id);
                if (orderedIds.length === list.length && orderedIds.length > 0) {
                    $1t.playlists.reorderItems(activePlaylistNode.value.nodeId, orderedIds);
                }
            }
        }
        plTrackDrag.value = { active: false, fromIdx: -1, name: '', x: 0, y: 0, overIdx: null, position: null };
    };

    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

function refreshActivePlaylist() {
    const lp = $1t.quickTag.value.loadedPath || '';
    if (lp.startsWith('__playlist__:')) {
        sortOption.value = '';
        sortDescending.value = false;
        $1t.loadPlaylistInQuickTag(lp.slice('__playlist__:'.length));
    }
}

function syncActivePlaylistWithState(): boolean {
    const lp = $1t.quickTag.value.loadedPath || '';
    if (!lp.startsWith('__playlist__:')) return false;
    const pid = lp.slice('__playlist__:'.length);
    if ($1t.playlistState.value.selectedNodeId !== pid) return false;
    const plTracks = $1t.playlistState.value.tracks.filter(t => t.available);
    const qtByPath = new Map($1t.quickTag.value.tracks.map(t => [t.path, t]));
    if (plTracks.length !== $1t.quickTag.value.tracks.length || plTracks.some(t => !qtByPath.has(t.path))) {
        refreshActivePlaylist();
        return true;
    }
    $1t.quickTag.value.tracks = plTracks.map(t => qtByPath.get(t.path)!);
    return false;
}

let pendingRestorePaths: string[] = [];
function reloadQuickTagKeepingSelection(preferredPaths?: string[]) {
    const current = $1t.quickTag.value.track.tracks.map(tr => tr.path);
    pendingRestorePaths = preferredPaths && preferredPaths.length > 0 ? [...preferredPaths] : current;
    const lp = $1t.quickTag.value.loadedPath || '';
    if (lp.startsWith('__playlist__:')) {
        $1t.loadPlaylistInQuickTag(lp.slice('__playlist__:'.length));
    } else if (lp === '__saved__') {
        $1t.loadSavedTracks();
    } else if (lp === '__library__') {
        $1t.loadLibraryTracksInQuickTag(pendingFilter.value);
    } else {
        $1t.loadQuickTag();
    }
}

const selectedTrackPaths = computed(() => $1t.quickTag.value.track.tracks.map(t => t.path));
const selectedTrackPath = computed(() => selectedTrackPaths.value.length === 1 ? selectedTrackPaths.value[0] : undefined);
const toolsTargetPaths = computed(() => toolsBatch.value ? tracks.value.map(t => t.path) : selectedTrackPaths.value);

function runToolAutoTag() {
    if (toolsTargetPaths.value.length === 1) onManualTag(toolsTargetPaths.value[0]);
    else if (toolsTargetPaths.value.length > 1) openAutoTagDialog(toolsTargetPaths.value);
}

function runToolConvert() {
    if (toolsTargetPaths.value.length === 1) onConvert(toolsTargetPaths.value[0]);
    else if (toolsTargetPaths.value.length > 1) openBatchConvertDialog(toolsTargetPaths.value);
}

function openInEdit(path: string) {
    $1t.editPath.value = path;
    router.push('/edit');
}

function openLocation(path: string) {
    const paneId = $1t.explorerState.value.activePaneId || 'left';
    $1t.explorer.revealFileInTab(paneId, path);
    router.push('/explorer');
}

const similarDialog = ref(false);
const similarTrackPath = ref<string | null>(null);
function openSimilarDialog(path: string) {
    similarTrackPath.value = path;
    similarDialog.value = true;
}

function toggleQuickTagLoadPause(jobId: string) {
    const job = $1t.quickTag.value.loadJobs.find(j => j.jobId === jobId);
    if (!job) return;
    const nextPaused = !job.paused;
    job.paused = nextPaused;
    $1t.send('quickTagLoadPause', { jobId, paused: nextPaused });
}

function cancelQuickTagLoad(jobId: string) {
    const job = $1t.quickTag.value.loadJobs.find(j => j.jobId === jobId);
    const isCurrent = job?.path === $1t.settings.value.path;
    $1t.send('quickTagLoadCancel', { jobId });
    $1t.quickTag.value.loadJobs = $1t.quickTag.value.loadJobs.filter(j => j.jobId !== jobId);
    if (isCurrent) {
        $1t.quickTag.value.wasLimited = true;
    }
}

function deleteSelectedFiles() {
    const paths = $1t.quickTag.value.track.tracks.map(tr => tr.path);
    if (paths.length === 0) return;
    $q.dialog({
        title: t('qt.ctx.delete'),
        message: t('qt.ctx.deleteConfirm'),
        persistent: false,
        ok: { color: 'red' },
        cancel: { color: '' },
    }).onOk(() => {
        if ($1t.player.value.path && paths.includes($1t.player.value.path)) {
            $1t.player.value.stop();
        }
        $1t.send('deleteFiles', { paths });
        setTimeout(() => {
            $1t.quickTag.value.track.removeAll();
            $1t.loadQuickTag();
        }, 50);
    });
}

const CONVERT_FORMATS = [
    { label: 'MP3 (320 kbps)', value: 'mp3_320' },
    { label: 'MP3 (VBR V0)', value: 'mp3_v0' },
    { label: 'FLAC (Lossless)', value: 'flac' },
    { label: 'WAV (16-bit PCM)', value: 'wav' },
    { label: 'AIFF (16-bit PCM)', value: 'aiff' },
    { label: 'M4A / AAC (256 kbps)', value: 'm4a_256' },
    { label: 'OGG Vorbis (q8)', value: 'ogg' },
];

const spectrogramDialog = ref(false);
const spectrogramPath = ref('');
const spectrogramScale = ref<'lin' | 'log'>('lin');
const spectrogramLoading = ref(false);
const spectrogramError = ref<string | undefined>(undefined);
const spectrogramUrl = computed(() => {
    if (!spectrogramDialog.value || !spectrogramPath.value) return '';
    return `${httpUrl()}/spectrogram?path=${encodeURIComponent(spectrogramPath.value)}&scale=${spectrogramScale.value}`;
});
watch([spectrogramPath, spectrogramScale], () => {
    if (spectrogramDialog.value) {
        spectrogramLoading.value = true;
        spectrogramError.value = undefined;
    }
});

function onSpectrogram(path: string) {
    spectrogramPath.value = path;
    spectrogramLoading.value = true;
    spectrogramError.value = undefined;
    spectrogramDialog.value = true;
}

const convertDialog = ref(false);
const convertPath = ref('');
const convertFormat = ref('mp3_320');
const convertDeleteOriginal = ref(false);
const converting = ref(false);
const convertDone = ref(false);

function contextTargetPaths(clickedPath: string): string[] {
    const sel = $1t.quickTag.value.track.tracks.map(t => t.path);
    if (sel.length > 1 && sel.includes(clickedPath)) return sel;
    return [clickedPath];
}

function onConvertOrBatch(paths: string[]) {
    if (paths.length > 1) openBatchConvertDialog(paths);
    else onConvert(paths[0]);
}

function onConvert(path: string) {
    convertPath.value = path;
    converting.value = false;
    convertDone.value = false;
    convertDialog.value = true;
}

function startConvert() {
    if (!convertPath.value || converting.value) return;
    converting.value = true;
    convertDone.value = false;
    if (convertDeleteOriginal.value && $1t.player.value.path == convertPath.value) {
        $1t.player.value.stop();
    }
    listen('convertAudioDone', events.on('convertAudioDone', (json) => {
        converting.value = false;
        if (json.status === 'ok') {
            convertDone.value = true;
            $q.notify({
                message: t('qt.convert.done', { path: json.outputPath }),
                color: 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3500,
            });
            // Original gone (trash/delete): keep the converted file selected instead
            reloadQuickTagKeepingSelection([convertDeleteOriginal.value && json.outputPath ? json.outputPath : convertPath.value]);
        } else {
            $q.notify({
                message: t('qt.convert.failed', { error: backendError(json) }),
                color: 'negative',
                position: 'top-right',
                timeout: 5000,
            });
        }
    }));
    $1t.send('convertAudio', {
        path: convertPath.value,
        format: convertFormat.value,
        deleteOriginal: convertDeleteOriginal.value,
    });
}

const autoTagDialog = ref(false);
const autoTagCustomPaths = ref<string[] | undefined>(undefined);
const autoTagRunning = ref(false);
const autoTagStopping = ref(false);
const autoTagDone = ref(false);
const selectedAutoTagProfile = ref($1t.settings.value.autoTaggerProfile || 'Default');
const autoTagProfiles = computed(() =>
    $1t.settings.value.autoTaggerProfiles.map((p: any) => p.name)
);

function openAutoTagDialog(customPaths?: string[]) {
    const targetCount = customPaths ? customPaths.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    autoTagCustomPaths.value = customPaths ? [...customPaths] : undefined;
    autoTagRunning.value = false;
    autoTagDone.value = false;
    selectedAutoTagProfile.value = $1t.settings.value.autoTaggerProfile || 'Default';
    $1t.loadATProfile(selectedAutoTagProfile.value);
    autoTagDialog.value = true;
}

function onSelectAutoTagProfile(name: string) {
    $1t.loadATProfile(name);
    $1t.saveSettings(false);
}

const autoRenameDialog = ref(false);
const autoRenameCustomPaths = ref<string[] | undefined>(undefined);
const renaming = ref(false);
const renameDone = ref(false);
const renameTotal = ref(0);
const renameDoneCount = ref(0);
const renameSkipped = ref(0);
/// Per file errors of the running/last tool (rename, loudness, convert) shown in its dialog
const toolLog = ref<{ path: string, error: string }[]>([]);
function logToolError(path: unknown, error: unknown) {
    toolLog.value.push({ path: String(path ?? ''), error: String(error ?? '') });
}
function stoppedSuffix(stopped: boolean, failed: number) {
    const parts: string[] = [];
    if (stopped) parts.push(t('qt.tool.stopped'));
    if (failed > 0) parts.push(t('qt.tool.failedCount', { count: failed }));
    return parts.length ? ` (${parts.join(', ')})` : '';
}
function stopAutoRename() {
    $1t.send('renamerStop');
}
const renamePreview = ref<[string, string][]>([]);
const selectedRenamerProfile = ref($1t.settings.value.renamerProfile || 'Default');
const renamerProfileNames = computed(() =>
    $1t.settings.value.renamerProfiles.map(p => p.name)
);
const renameConfig = ref({
    path: '',
    outDir: '' as string | undefined,
    template: '%artist% - %title%',
    copy: false,
    subfolders: true,
    overwrite: false,
    separator: ', ',
    keepSubfolders: false,
});

function applyRenamerProfileToModal(name: string) {
    const p = $1t.settings.value.renamerProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.renamer;
    renameConfig.value = {
        path: $1t.settings.value.path || '',
        outDir: saved.outDir || '',
        template: saved.template || '%artist% - %title%',
        copy: !!saved.copy,
        subfolders: saved.subfolders !== false,
        overwrite: !!saved.overwrite,
        separator: saved.separator || ', ',
        keepSubfolders: !!saved.keepSubfolders,
    };
}

function onSelectRenamerProfile(name: string) {
    $1t.settings.value.renamerProfile = name;
    applyRenamerProfileToModal(name);
    $1t.saveSettings(false);
    updateRenamePreview();
}

function openAutoRenameDialog(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    autoRenameCustomPaths.value = custom;
    selectedRenamerProfile.value = $1t.settings.value.renamerProfile || renamerProfileNames.value[0] || 'Default';
    applyRenamerProfileToModal(selectedRenamerProfile.value);
    renaming.value = false;
    renameDone.value = false;
    autoRenameDialog.value = true;
    updateRenamePreview();
}

function updateRenamePreview() {
    const previewFiles = autoRenameCustomPaths.value
        ? autoRenameCustomPaths.value.slice(0, 3)
        : tracks.value.slice(0, 3).map(t => t.path);
    if (!autoRenameDialog.value || !renameConfig.value.template?.trim() || previewFiles.length === 0) {
        renamePreview.value = [];
        return;
    }
    listen('renamer', events.onPrefix('renamer', (json) => {
        if (json.action === 'renamerPreview') {
            renamePreview.value = json.files ?? [];
        }
    }));
    $1t.send('renamerPreview', {
        config: {
            ...renameConfig.value,
            outDir: renameConfig.value.outDir?.trim() ? renameConfig.value.outDir.trim() : null,
        },
        files: previewFiles,
    });
}

function startAutoRenameFiltered() {
    const targetFiles = autoRenameCustomPaths.value
        ? [...autoRenameCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || !renameConfig.value.template?.trim() || renaming.value) return;
    renaming.value = true;
    renameDone.value = false;
    renameTotal.value = 0;
    renameDoneCount.value = 0;
    renameSkipped.value = 0;
    toolLog.value = [];

    if (!renameConfig.value.copy && $1t.player.value.path && targetFiles.includes($1t.player.value.path)) {
        $1t.player.value.stop();
    }

    // Persist renamer preferences
    $1t.settings.value.renamer.template = renameConfig.value.template;
    $1t.settings.value.renamer.outDir = renameConfig.value.outDir;
    $1t.settings.value.renamer.copy = renameConfig.value.copy;
    $1t.settings.value.renamer.overwrite = renameConfig.value.overwrite;
    $1t.saveSettings(false);

    listen('renamer', events.onPrefix('renamer', (json) => {
        if (json.action === 'renamerStart') {
            renameTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'renamerProgress') {
            renameDoneCount.value = json.done ?? renameDoneCount.value;
            if (json.outcome?.state === 'failed') logToolError(json.outcome.from, json.outcome.error);
        } else if (json.action === 'renamerDone') {
            renaming.value = false;
            renameDone.value = true;
            const results: RenameOutcome[] = json.results ?? [];
            renameDoneCount.value = results.length;
            renameSkipped.value = results.filter(r => r.state === 'skipped').length;
            // Progress events are throttled: rebuild the failure log from the full result
            toolLog.value = results.filter(r => r.state === 'failed').map(r => ({ path: r.from, error: r.error ?? '' }));
            if (json.error) logToolError(targetFiles[0], json.error);
            const failed = toolLog.value.length;
            $q.notify({
                message: t('renamer.done') + stoppedSuffix(!!json.stopped, failed),
                color: json.stopped || failed > 0 || json.error ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            // Files got new paths: reload the list pointing the selection to the renamed files
            const moved = new Map(results.filter(r => r.state === 'done').map(r => [r.from, r.to]));
            if (moved.size > 0) {
                reloadQuickTagKeepingSelection(targetFiles.map(p => moved.get(p) ?? p));
            }
        }
    }));

    $1t.send('renamerStart', {
        config: {
            ...renameConfig.value,
            outDir: renameConfig.value.outDir?.trim() ? renameConfig.value.outDir.trim() : null,
        },
        files: targetFiles,
    });
}

const loudnessDialog = ref(false);
const loudnessCustomPaths = ref<string[] | undefined>(undefined);
const loudnessRunning = ref(false);
const loudnessStopping = ref(false);
const loudnessTotal = ref(0);
const loudnessDoneCount = ref(0);
const selectedLoudnessProfile = ref($1t.settings.value.loudnessProfile || 'Default');
const loudnessProfileNames = computed(() =>
    $1t.settings.value.loudnessProfiles.map(p => p.name)
);
const loudnessConfig = ref({
    path: '',
    subfolders: true,
    target: -18,
    mode: 'both' as 'track' | 'album' | 'both',
    preventClipping: true,
    skipTagged: false,
    dryRun: false,
    apply: 'none' as 'none' | 'track' | 'album',
    backup: true,
});

function applyLoudnessProfileToModal(name: string) {
    const p = $1t.settings.value.loudnessProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.loudness;
    loudnessConfig.value = {
        path: $1t.settings.value.path || '',
        subfolders: saved.subfolders !== false,
        target: saved.target ?? -18,
        mode: saved.mode ?? 'both',
        preventClipping: saved.preventClipping !== false,
        skipTagged: !!saved.skipTagged,
        dryRun: !!saved.dryRun,
        apply: saved.apply ?? 'none',
        backup: saved.backup !== false,
    };
}

function onSelectLoudnessProfile(name: string) {
    $1t.settings.value.loudnessProfile = name;
    applyLoudnessProfileToModal(name);
    $1t.saveSettings(false);
}

function openLoudnessDialog(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    loudnessCustomPaths.value = custom;
    selectedLoudnessProfile.value = $1t.settings.value.loudnessProfile || loudnessProfileNames.value[0] || 'Default';
    applyLoudnessProfileToModal(selectedLoudnessProfile.value);
    loudnessRunning.value = false;
    loudnessTotal.value = 0;
    loudnessDoneCount.value = 0;
    loudnessDialog.value = true;
}

function stopLoudnessFiltered() {
    // Stays running until loudnessDone (files in flight finish first)
    loudnessStopping.value = true;
    $1t.stopLoudness();
}

function startLoudnessFiltered() {
    const targetFiles = loudnessCustomPaths.value
        ? [...loudnessCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || loudnessRunning.value) return;
    const changesAudio = loudnessConfig.value.apply !== 'none' && !loudnessConfig.value.dryRun;

    if (changesAudio && $1t.player.value.path && targetFiles.includes($1t.player.value.path)) {
        $1t.player.value.stop();
    }

    $1t.settings.value.loudness = JSON.parse(JSON.stringify(loudnessConfig.value));
    $1t.saveSettings(false);

    loudnessRunning.value = true;
    loudnessStopping.value = false;
    loudnessTotal.value = targetFiles.length;
    loudnessDoneCount.value = 0;
    toolLog.value = [];
    let loudnessFailed = 0;
    const seen = new Set<string>();

    listen('loudness', events.onPrefix('loudness', (json) => {
        if (json.action === 'loudnessStart') {
            loudnessTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'loudnessProgress') {
            // Status is { track: { path, state, error }, progress }
            const tr = json.status?.track ?? json.status;
            const p = tr?.path;
            const state = tr?.state;
            if (p && (state === 'written' || state === 'skipped' || state === 'failed' || (loudnessConfig.value.dryRun && state === 'analyzed'))) {
                if (state === 'failed' && !seen.has(p)) {
                    loudnessFailed += 1;
                    logToolError(p, tr?.error);
                }
                seen.add(p);
                loudnessDoneCount.value = seen.size;
            }
        } else if (json.action === 'loudnessDone') {
            const stopped = loudnessStopping.value;
            loudnessRunning.value = false;
            loudnessStopping.value = false;
            $q.notify({
                message: t('qt.lnModal.finished') + stoppedSuffix(stopped, loudnessFailed),
                color: loudnessFailed > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            // Tags (and maybe audio) changed: refresh so the list shows the new values
            if (!loudnessConfig.value.dryRun && loudnessDoneCount.value > loudnessFailed) {
                reloadQuickTagKeepingSelection(targetFiles);
            }
        }
    }));

    $1t.send('loudnessStart', {
        config: {
            ...loudnessConfig.value,
            skipTagged: loudnessConfig.value.skipTagged && !loudnessConfig.value.dryRun,
            apply: changesAudio ? loudnessConfig.value.apply : 'none',
            threads: 0,
        },
        files: targetFiles,
    });
}

const batchConvertDialog = ref(false);
const batchConvertCustomPaths = ref<string[] | undefined>(undefined);
const batchConverting = ref(false);
const batchConvertTotal = ref(0);
const batchConvertDoneCount = ref(0);
const selectedConverterProfile = ref($1t.settings.value.converterProfile || 'Default');
const converterProfileNames = computed(() =>
    $1t.settings.value.converterProfiles.map(p => p.name)
);
const batchConvertConfig = ref({
    outDir: '' as string | undefined,
    subfolders: true,
    keepSubfolders: false,
    format: 'mp3_320',
    sampleRate: null as number | null,
    channels: null as number | null,
    skipSameFormat: true,
    overwrite: false,
    copyTags: true,
    originalAction: 'keep' as 'keep' | 'trash' | 'delete',
});

function applyConverterProfileToModal(name: string) {
    const p = $1t.settings.value.converterProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.converter;
    batchConvertConfig.value = {
        outDir: saved.outDir || '',
        subfolders: saved.subfolders !== false,
        keepSubfolders: !!saved.keepSubfolders,
        format: saved.format || 'mp3_320',
        sampleRate: saved.sampleRate ?? null,
        channels: saved.channels ?? null,
        skipSameFormat: saved.skipSameFormat !== false,
        overwrite: !!saved.overwrite,
        copyTags: saved.copyTags !== false,
        originalAction: saved.originalAction || 'keep',
    };
}

function onSelectConverterProfile(name: string) {
    $1t.settings.value.converterProfile = name;
    applyConverterProfileToModal(name);
    $1t.saveSettings(false);
}

function openBatchConvertDialog(customPaths?: string[]) {
    const targetCount = customPaths ? customPaths.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    batchConvertCustomPaths.value = customPaths ? [...customPaths] : undefined;
    selectedConverterProfile.value = $1t.settings.value.converterProfile || converterProfileNames.value[0] || 'Default';
    applyConverterProfileToModal(selectedConverterProfile.value);
    batchConverting.value = false;
    batchConvertTotal.value = 0;
    batchConvertDoneCount.value = 0;
    batchConvertDialog.value = true;
}

function stopBatchConvert() {
    $1t.send('converterStop');
}

function startBatchConvert() {
    const targetFiles = batchConvertCustomPaths.value
        ? [...batchConvertCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || batchConverting.value) return;
    if (batchConvertConfig.value.originalAction !== 'keep' && $1t.player.value.path && targetFiles.includes($1t.player.value.path)) {
        $1t.player.value.stop();
    }

    $1t.settings.value.converter = Object.assign({}, $1t.settings.value.converter, batchConvertConfig.value);
    $1t.saveSettings(false);

    batchConverting.value = true;
    batchConvertTotal.value = targetFiles.length;
    batchConvertDoneCount.value = 0;
    toolLog.value = [];
    let convertFailed = 0;
    const convertedTo = new Map<string, string>();

    listen('converter', events.onPrefix('converter', (json) => {
        if (json.action === 'converterStart') {
            batchConvertTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'converterProgress') {
            batchConvertDoneCount.value += 1;
            if (json.status?.state === 'failed') {
                convertFailed += 1;
                logToolError(json.status.path, json.status.error);
            } else if (json.status?.state === 'done' && json.status.outputPath) {
                convertedTo.set(json.status.path, json.status.outputPath);
            }
        } else if (json.action === 'converterDone') {
            batchConverting.value = false;
            const stopped = !!json.stopped;
            $q.notify({
                message: t('converter.done') + stoppedSuffix(stopped, convertFailed),
                color: stopped || convertFailed > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            if (convertedTo.size > 0) {
                // Original may have been replaced/removed: select the converted files
                const keepOriginal = batchConvertConfig.value.originalAction === 'keep';
                reloadQuickTagKeepingSelection(keepOriginal ? targetFiles : targetFiles.map(p => convertedTo.get(p) ?? p));
            }
        }
    }));

    $1t.send('converterStart', {
        config: {
            ...batchConvertConfig.value,
            outDir: batchConvertConfig.value.outDir?.trim() ? batchConvertConfig.value.outDir.trim() : null,
        },
        files: targetFiles,
    });
}

const analyzerDialog = ref(false);
const analyzerCustomPaths = ref<string[] | undefined>(undefined);
const analyzing = ref(false);
const analyzerStopping = ref(false);
const analyzerTotal = ref(0);
const analyzerDoneCount = ref(0);
const selectedAnalyzerProfile = ref($1t.settings.value.analyzerProfile || 'Default');
const analyzerProfileNames = computed(() =>
    $1t.settings.value.analyzerProfiles.map(p => p.name)
);
const analyzerConfig = ref({
    subfolders: true,
    analyzeBpm: true,
    analyzeKey: true,
    keyFormat: 'camelot' as 'camelot' | 'openkey' | 'standard',
    overwriteBpm: false,
    overwriteKey: false,
    dryRun: false,
    roundBpm: true,
    analyzeSimilarity: true,
    forceReanalyzeSimilarity: false,
    useDiscogsEffnet: true,
    saveGenreFromModel: false,
    overwriteGenre: false,
});

function applyAnalyzerProfileToModal(name: string) {
    const p = $1t.settings.value.analyzerProfiles.find(x => x.name === name);
    const saved = p?.config || $1t.settings.value.analyzer;
    analyzerConfig.value = {
        subfolders: saved.subfolders !== false,
        analyzeBpm: saved.analyzeBpm !== false,
        analyzeKey: saved.analyzeKey !== false,
        keyFormat: saved.keyFormat || 'camelot',
        overwriteBpm: !!saved.overwriteBpm,
        overwriteKey: !!saved.overwriteKey,
        dryRun: !!saved.dryRun,
        roundBpm: saved.roundBpm !== false,
        analyzeSimilarity: saved.analyzeSimilarity !== false,
        forceReanalyzeSimilarity: !!saved.forceReanalyzeSimilarity,
        useDiscogsEffnet: saved.useDiscogsEffnet !== false,
        saveGenreFromModel: !!saved.saveGenreFromModel,
        overwriteGenre: !!saved.overwriteGenre,
    };
}

function onSelectAnalyzerProfile(name: string) {
    $1t.settings.value.analyzerProfile = name;
    applyAnalyzerProfileToModal(name);
    $1t.saveSettings(false);
}

function openAnalyzerDialog(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    analyzerCustomPaths.value = custom;
    selectedAnalyzerProfile.value = $1t.settings.value.analyzerProfile || analyzerProfileNames.value[0] || 'Default';
    applyAnalyzerProfileToModal(selectedAnalyzerProfile.value);
    analyzing.value = false;
    analyzerTotal.value = 0;
    analyzerDoneCount.value = 0;
    analyzerDialog.value = true;
}

function stopAnalyzerFiltered() {
    analyzerStopping.value = true;
    $1t.send('analyzerStop');
}

const repairDialog = ref(false);
const repairCustomPaths = ref<string[] | undefined>(undefined);
const repairProcessed = computed(() => repairState.okCount + repairState.needsFixCount + repairState.fixedCount + repairState.failedCount);

function openRepairDialog(target?: string | string[]) {
    const custom = Array.isArray(target) ? [...target] : (target ? [target] : undefined);
    const targetCount = custom ? custom.length : tracks.value.length;
    if (targetCount == 0 || $1t.lock.value.locked) return;
    repairCustomPaths.value = custom;
    repairDialog.value = true;
}

function stopRepairFiltered() {
    repairState.stopping = true;
    $1t.send('repairStop');
}

function startRepairFiltered(dryRun: boolean) {
    const targetFiles = repairCustomPaths.value
        ? [...repairCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || repairState.running) return;
    resetRepairRun(dryRun);
    listen('repair', events.onPrefix('repair', (json) => {
        if (json.action === 'repairDone') {
            $q.notify({
                message: t('repair.done') + stoppedSuffix(!!json.stopped, repairState.failedCount),
                color: json.stopped || repairState.failedCount > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
            if (!dryRun && repairState.fixedCount > 0) {
                reloadQuickTagKeepingSelection(targetFiles);
            }
        }
    }));
    $1t.send('repairStart', {
        config: {
            path: $1t.settings.value.path || targetFiles[0],
            subfolders: false,
            dryRun,
        },
        files: targetFiles,
    });
}

function startAnalyzerFiltered() {
    const targetFiles = analyzerCustomPaths.value
        ? [...analyzerCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetFiles.length == 0 || analyzing.value) return;
    $1t.settings.value.analyzer = Object.assign({}, $1t.settings.value.analyzer, analyzerConfig.value);
    $1t.saveSettings(false);

    analyzing.value = true;
    analyzerStopping.value = false;
    analyzerTotal.value = targetFiles.length;
    analyzerDoneCount.value = 0;
    let analyzerFailed = 0;
    let firstAnalyzerError = '';

    listen('analyzer', events.onPrefix('analyzer', (json) => {
        if (json.action === 'analyzerStart') {
            analyzerTotal.value = json.files ?? targetFiles.length;
        } else if (json.action === 'analyzerProgress') {
            // Results arriving after Stop are files that were in flight: they did finish, count them
            analyzerDoneCount.value += 1;
            if (json.status?.state === 'failed' || json.status?.similarityStatus?.startsWith('failed')) {
                analyzerFailed += 1;
                if (!firstAnalyzerError) {
                    const name = String(json.status?.path || '').split(/[\\/]/).pop();
                    const err = json.status?.error || json.status?.similarityStatus || '';
                    firstAnalyzerError = err ? `${name}: ${err}` : String(name || '');
                }
            }
        } else if (json.action === 'analyzerDone') {
            analyzing.value = false;
            analyzerStopping.value = false;
            const stopped = !!json.stopped;
            $q.notify({
                message: t('analyzer.done') + stoppedSuffix(stopped, analyzerFailed),
                caption: analyzerFailed > 0 ? firstAnalyzerError : undefined,
                color: stopped || analyzerFailed > 0 ? 'warning' : 'positive',
                textColor: 'black',
                position: 'top-right',
                timeout: analyzerFailed > 0 ? 8000 : 3000,
            });
            if (!analyzerConfig.value.dryRun && analyzerDoneCount.value > 0) {
                reloadQuickTagKeepingSelection(targetFiles);
            }
        }
    }));

    $1t.send('analyzerStart', {
        config: { ...analyzerConfig.value },
        files: targetFiles,
    });
}

function stopAutoTagFiltered() {
    // Stays running (spinner) until taggingDone: tracks being tagged right now still finish
    autoTagStopping.value = true;
    $1t.send('stopTagging');
}

async function startAutoTagFiltered() {
    const targetPaths = autoTagCustomPaths.value
        ? [...autoTagCustomPaths.value]
        : tracks.value.map(t => t.path);
    if (targetPaths.length == 0 || $1t.lock.value.locked || autoTagRunning.value) return;

    const m3u = targetPaths.map(p => encodeURIComponent(p)).join('\n');
    const playlist: UIPlaylist = {
        filename: 'quicktag.m3u',
        format: 'm3u',
        data: `data:audio/x-mpegurl;base64,${btoa(m3u)}`,
    };

    if ($1t.config.value.platforms.length == 0) {
        $1t.autoTaggerPlaylist.value = playlist;
        autoTagDialog.value = false;
        $q.notify({
            message: t('qt.needPlatform'),
            color: 'warning',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
        router.push('/autotagger');
        return;
    }

    await releaseTrack();
    autoTagRunning.value = true;
    autoTagStopping.value = false;
    autoTagDone.value = false;
    $1t.saveSettings(false);
    $1t.config.value.type = 'autoTagger';
    const config = JSON.parse(JSON.stringify($1t.config.value));

    listen('taggingDone', events.on('taggingDone', () => {
        const stopped = autoTagStopping.value;
        autoTagRunning.value = false;
        autoTagStopping.value = false;
        autoTagDone.value = true;
        $q.notify({
            message: t('qt.atModal.done') + stoppedSuffix(stopped, 0),
            color: 'positive',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
        noArtCacheList.value.push(...targetPaths);
        reloadQuickTagKeepingSelection(targetPaths);
    }));

    setTimeout(() => {
        $1t.send('startTagging', {
            config,
            playlist,
        });
    }, 100);
}
const saveDialog = ref(false);
const noteDialog = ref(false);
const filter = computed({
    get: () => $1t.quickTag.value.filterText,
    set: (v) => { $1t.quickTag.value.filterText = v; },
});
const sortDescending = ref(false);
const sortOption = ref('title');
const failedDialog = ref(false);
const manualTagPath = ref<string | undefined>(undefined);
// Listeners of the tools run from this screen: a new run of a tool replaces the previous run's
// listener, and leaving the screen stops them all
const runListeners = new Map<string, () => void>();
function listen(key: string, off: () => void) {
    runListeners.get(key)?.();
    runListeners.set(key, off);
}
onBeforeUnmount(() => {
    runListeners.forEach((off) => off());
    runListeners.clear();
});

const editTagsPath = ref<string | undefined>(undefined);
const noArtCacheList = ref<string[]>([])

let afterSave: undefined | Function = undefined;

// Click on track card
function trackClick(track: QTTrack, event: MouseEvent) {
    const mod = event.ctrlKey || event.metaKey || ($1t.info.value.os == 'macos' && event.altKey);

    // Range selection: Shift+Click or Ctrl/Cmd+Shift+Click
    if (event.shiftKey) {
        event.preventDefault();
        event.stopPropagation();
        event.stopImmediatePropagation();

        if (selectionCursor === -1 && $1t.quickTag.value.track.tracks.length > 0) {
            selectionCursor = tracks.value.findIndex(t => t.path == $1t.quickTag.value.track.tracks[0].path);
        }
        const currentIndex = tracks.value.findIndex(t => t.path == track.path);
        if (currentIndex === -1) return;
        if (selectionCursor === -1) {
            selectionCursor = currentIndex;
            $1t.loadQTTrack(track);
            return;
        }

        const startIndex = Math.min(selectionCursor, currentIndex);
        const endIndex = Math.max(selectionCursor, currentIndex);

        if (!mod) {
            $1t.quickTag.value.track.removeAll();
        }
        for (let i = startIndex; i <= endIndex; i++) {
            $1t.addQTTrack(tracks.value[i]);
        }
        return;
    }

    // Add/remove single track with Ctrl/Cmd (or Option on macOS)
    if (mod) {
        event.preventDefault();
        event.stopPropagation();
        event.stopImmediatePropagation();

        selectionCursor = tracks.value.findIndex(t => t.path == track.path);
        $1t.toggleQTTrack(track);
        return;
    }

    // Normal click: if only this track is selected, do nothing; if multiple are selected, collapse to this single track
    if ($1t.quickTag.value.track.tracks.length === 1 && $1t.quickTag.value.track.isSelected(track)) return;
    selectionCursor = tracks.value.findIndex(t => t.path == track.path);
    $1t.loadQTTrack(track);
}

// Save dialog callback
async function saveDialogCallback(save: boolean) {
    saveDialog.value = false;
    if (save) {
        const savedOk = await $1t.saveQTTrack();
        if (savedOk) {
            $q.notify({
                message: t('qt.tagsSaved'),
                color: 'primary',
                textColor: 'black',
                timeout: 500,
                position: 'top-right'
            });
        }
    }
    $1t.loadQTTrack(undefined, true);
    // focus on custom tags fix
    setTimeout(() => { $1t.quickTagUnfocus(); }, 50);

    // Do after save action
    if (afterSave) {
        afterSave();
        afterSave = undefined;
    }
}

// Select folder and load tracks
function selectFolder() {
    $1t.browse('qt');
}

// Focus
const noteDialogInput = ref<HTMLElement | undefined>();
function onNoteDialogShow() {
    noteDialogInput.value?.focus();
}

// Sort by option
function sort(option: string) {
    if (sortOption.value != option) {
        // reset sort direction
        sortDescending.value = false;
        sortOption.value = option;
    } else {
        sortDescending.value = !sortDescending.value;
    }
    // Unselect first
    $1t.quickTag.value.track.removeAll();
    filterTracks();
}

/// Filter tracks with search and sorting
type FilterOp = 'contains' | 'not_contains' | 'equals' | 'not_equals' | 'empty' | 'not_empty' | 'gt' | 'lt' | 'between';

interface FilterRule {
    column: string;
    op: FilterOp;
    value: string;
}

interface FilterGroup {
    match: 'and' | 'or';
    rules: FilterRule[];
}

const FILTER_OPERATORS = computed<{ label: string; value: FilterOp }[]>(() =>
    (['contains', 'not_contains', 'equals', 'not_equals', 'empty', 'not_empty', 'gt', 'lt', 'between'] as FilterOp[])
        .map(value => ({ label: opLabel(value), value }))
);

const showFilterBuilder = computed({
    get: () => $1t.quickTag.value.showFilterBuilder,
    set: (v) => { $1t.quickTag.value.showFilterBuilder = v; },
});
const groupCombinator = computed<'and' | 'or'>({
    get: () => $1t.quickTag.value.groupCombinator,
    set: (v) => { $1t.quickTag.value.groupCombinator = v; },
});
const filterGroups = computed<FilterGroup[]>({
    get: () => $1t.quickTag.value.filterGroups,
    set: (v) => { $1t.quickTag.value.filterGroups = v; },
});

const filterColumnOptions = computed(() =>
    getFilterableColumns($1t.settings.value.quickTag.extraColumns ?? [])
        .map(c => ({ label: fieldLabel(c.id, c.label), value: c.id }))
);

const activeRuleCount = computed(() =>
    filterGroups.value.reduce((acc, g) =>
        acc + g.rules.filter(r => r.op === 'empty' || r.op === 'not_empty' || r.value.trim() !== '').length, 0)
);

function addFilterGroup() {
    filterGroups.value.push({ match: 'and', rules: [{ column: 'title', op: 'contains', value: '' }] });
}

function removeFilterGroup(gi: number) {
    filterGroups.value.splice(gi, 1);
    filterTracks();
}

function addFilterRule(gi: number) {
    filterGroups.value[gi].rules.push({ column: 'title', op: 'contains', value: '' });
}

function removeFilterRule(gi: number, ri: number) {
    filterGroups.value[gi].rules.splice(ri, 1);
    if (filterGroups.value[gi].rules.length === 0) {
        filterGroups.value.splice(gi, 1);
    }
    filterTracks();
}

function clearFilterGroups() {
    filterGroups.value = [{ match: 'and', rules: [{ column: 'genre', op: 'contains', value: '' }] }];
    filterTracks();
}

function matchRule(track: QTTrack, rule: FilterRule): boolean {
    const val = rule.value.trim();
    if (rule.op !== 'empty' && rule.op !== 'not_empty' && val === '') return true;

    const { text, num } = getColumnFilterValue(track, rule.column);
    const lowerText = text.toLowerCase();
    const lowerVal = val.toLowerCase();

    switch (rule.op) {
        case 'empty':
            return text.trim() === '';
        case 'not_empty':
            return text.trim() !== '';
        case 'contains':
            return lowerText.includes(lowerVal);
        case 'not_contains':
            return !lowerText.includes(lowerVal);
        case 'equals':
            return num !== undefined && !Number.isNaN(Number(val)) ? num === Number(val) : lowerText === lowerVal;
        case 'not_equals':
            return num !== undefined && !Number.isNaN(Number(val)) ? num !== Number(val) : lowerText !== lowerVal;
        case 'gt': {
            const target = Number(val);
            return num !== undefined && Number.isFinite(target) && num > target;
        }
        case 'lt': {
            const target = Number(val);
            return num !== undefined && Number.isFinite(target) && num < target;
        }
        case 'between': {
            const parts = val.split(/[-,;]/).map(s => Number(s.trim())).filter(n => Number.isFinite(n));
            if (parts.length < 2 || num === undefined) return false;
            const min = Math.min(parts[0], parts[1]);
            const max = Math.max(parts[0], parts[1]);
            return num >= min && num <= max;
        }
    }
}

function filterTracks(keepSelection = false) {
    let t = (() => {
        let tracks = $1t.quickTag.value.tracks;

        const pf = pendingFilter.value;
        if (pf && pf !== 'duplicates') {
            const analyzedSet = analyzedPathSet.value;
            tracks = tracks.filter(t => matchesPending(t, pf, analyzedSet));
        }

        if (filter.value) {
            let newFilter = filter.value.toLowerCase();
            tracks = tracks.filter((t) => 
                t.title.toLowerCase().includes(newFilter) ||
                t.path.toLowerCase().includes(newFilter) ||
                t.artists.some((a: any) => a.toLowerCase().includes(newFilter)) ||
                (t.mood ?? '').toLowerCase().includes(newFilter) ||
                (t.key ?? '').toLowerCase().includes(newFilter) ||
                (t.bpm ? String(t.bpm).includes(newFilter) : false) ||
                (t.year ? String(t.year).includes(newFilter) : false) ||
                t.format.toLowerCase().includes(newFilter) ||
                t.getAllCustom().some((i: CustomTagInfo) => i.value.toLowerCase().includes(newFilter)) ||
                (t.genres ?? []).some((i: any) => i.toLowerCase().includes(newFilter)) ||
                columnValue(t, 'album').toLowerCase().includes(newFilter) ||
                columnValue(t, 'label').toLowerCase().includes(newFilter)
            );
        }

        // Apply grouped column filters
        const activeGroups = filterGroups.value.filter(g =>
            g.rules.some(r => r.op === 'empty' || r.op === 'not_empty' || r.value.trim() !== '')
        );
        if (activeGroups.length > 0) {
            tracks = tracks.filter((t) => {
                const groupResults = activeGroups.map((g) => {
                    const activeRules = g.rules.filter(r => r.op === 'empty' || r.op === 'not_empty' || r.value.trim() !== '');
                    return g.match === 'and'
                        ? activeRules.every(r => matchRule(t, r))
                        : activeRules.some(r => matchRule(t, r));
                });
                return groupCombinator.value === 'and'
                    ? groupResults.every(Boolean)
                    : groupResults.some(Boolean);
            });
        }
        if (!sortOption.value) return tracks;

        // Sort
        tracks.sort((a, b) => {
            let va, vb;
            switch (sortOption.value) {
                // Arrays
                case 'artist':
                case 'genre':
                    va = a[`${sortOption.value}s`].join(', ').toLowerCase();
                    vb = b[`${sortOption.value}s`].join(', ').toLowerCase();
                    break;
                case 'duration':
                case 'bitrate':
                case 'sampleRate':
                case 'bitDepth':
                case 'channels':
                case 'fileSize':
                case 'modifiedAt':
                    va = (a as any)[sortOption.value] ?? 0;
                    vb = (b as any)[sortOption.value] ?? 0;
                    break;
                default:
                    // Extra tag columns
                    if (getTagColumn(sortOption.value)) {
                        va = columnValue(a, sortOption.value).toLowerCase();
                        vb = columnValue(b, sortOption.value).toLowerCase();
                        break;
                    }
                    va = (a as any)[sortOption.value]??''.toLowerCase();
                    vb = (b as any)[sortOption.value]??''.toLowerCase();
                    break;
            }

            // Compare
            if (va < vb) {
                return -1;
            }
            if (va > vb) {
                return 1;
            }
            return 0;
        });
        if (sortDescending.value) tracks.reverse();

        return tracks;
    })();

    // Unselect only when user-initiated filter changed list length, never on tab restore or streaming
    if (!keepSelection && tracks.value.length != t.length) {
        $1t.quickTag.value.track.removeAll();
    }
    tracks.value = t;

    // Only recompute scrollWidth on explicit filter/sort/initial load, not on every streaming chunk
    if (!keepSelection) {
        fixTracklistWidth();
    }
}

let streamFilterTimer: any = null;
function scheduleStreamFilter() {
    if ($1t.quickTag.value.loadJobs.length === 0) {
        clearTimeout(streamFilterTimer);
        streamFilterTimer = null;
        filterTracks(true);
        return;
    }
    if (streamFilterTimer) return;
    streamFilterTimer = setTimeout(() => {
        streamFilterTimer = null;
        filterTracks(true);
    }, 1000);
}

/// Find index of selected track in tracklist
function findIndex(highest: boolean = true) {
    var finalIndex = -1;
    for (let i=0; i < $1t.quickTag.value.track.tracks.length; i++) {
        let index = tracks.value.findIndex(t => t.path == $1t.quickTag.value.track.tracks[i].path);
        // Get at least some index
        if (finalIndex == -1 && index != -1) {
            finalIndex = index;
            continue;
        }
        // Highest index
        if (highest && index > finalIndex) {
            finalIndex = index;
            continue;
        }
        // Lowest index
        if (!highest && index != -1 && index < finalIndex) {
            finalIndex = index;
            continue;
        }
    }
    return finalIndex;
}

// On scroll event
const tracklistScrollLeft = ref(0);
function onScroll(e: Event) {
    const el = e.target as HTMLElement | null;
    tracklistScrollLeft.value = el?.scrollLeft || 0;
    if (el) {
        const st = el.scrollTop || 0;
        $1t.quickTag.value.scrollTop = st;
        $1t.quickTag.value.scrollIndex = Math.floor(st / 32);
    }
    // Fix width
    fixTracklistWidth(true);
}

/// Save or discard pending Quick Tag changes and unselect, so its keybinds don't apply
async function releaseTrack() {
    if ($1t.quickTag.value.track.isChanged()) {
        let promise = new Promise((res, _) => afterSave = res);
        $1t.onQuickTagEvent('onUnsavedChanges');
        await promise;
    }
    $1t.quickTag.value.track.removeAll();
}

// Open auto tag profile modal for one or more tracks
function onManualTag(target: string | string[]) {
    if ($1t.lock.value.locked) return;
    autoTagCustomPaths.value = Array.isArray(target) ? [...target] : [target];
    autoTagRunning.value = false;
    autoTagDone.value = false;
    selectedAutoTagProfile.value = $1t.settings.value.autoTaggerProfile || 'Default';
    $1t.loadATProfile(selectedAutoTagProfile.value);
    autoTagDialog.value = true;
}

// Open tag editor
async function onEditTags(path: string) {
    await releaseTrack();
    editTagsPath.value = path;
}

// Tag editor closed, reload to show the new tags
function onEditTagsDone(saved: boolean) {
    const path = editTagsPath.value!;
    editTagsPath.value = undefined;
    if (!saved) {
        const tr = $1t.quickTag.value.tracks.find(t => t.path === path);
        if (tr) $1t.loadQTTrack(tr, true);
        return;
    }
    noArtCacheList.value.push(path);
    reloadQuickTagKeepingSelection([path]);
}

// Manual tagging done
function onManualTagDone() {
    const path = manualTagPath.value!;
    noArtCacheList.value.push(path);
    manualTagPath.value = undefined;
    reloadQuickTagKeepingSelection([path]);
}

/// Export playlist from selected tracks or filtered
function generatePlaylist() {
    let paths = $1t.quickTag.value.track.tracks.map(t => t.path);
    if (paths.length == 0) {
        paths = tracks.value.map(t => t.path);
    }
    $1t.send('generatePlaylist', { paths });
}

// Scroll to track index
const virtualScrollRef = ref<any>(undefined);
const tracklist = computed<HTMLElement | undefined>(() => virtualScrollRef.value?.$el as HTMLElement | undefined);
function scrollToIndex(index: number) {
    if (virtualScrollRef.value?.scrollTo) {
        virtualScrollRef.value.scrollTo(index, 'center');
    } else if (tracklist.value) {
        setVerticalScrollPosition(tracklist.value, index * 32 - tracklist.value.clientHeight / 2, 250);
    }
}

/// Update tracklist width to fit
const tracklistWidth = ref('100%');
/// User resized column widths as CSS variables
const columnWidthVars = computed(() => Object.fromEntries(
    Object.entries($1t.settings.value.quickTag.columnWidths ?? {}).map(([id, w]) => [columnVar(id), `${w}px`])
));
function fixTracklistWidth(force = false) {
    if (force) {
        if (tracklist.value) {
            tracklistWidth.value = `${tracklist.value!.scrollWidth}px`;
        }
        return;
    }
    tracklistWidth.value = '100%';
    setTimeout(() => {
        if (tracklist.value) {
            tracklistWidth.value = `${tracklist.value!.scrollWidth}px`;
        }
    }, 20);
}
let resizeListener = () => fixTracklistWidth();
window.addEventListener('resize', resizeListener);
// Side panel resized or hidden
window.addEventListener('panelresize', resizeListener);

// Update track list
let tracks: Ref<QTTrack[]> = ref([]);
watch(() => $1t.quickTag.value.tracks.length, () => scheduleStreamFilter());

/// Index of track for selection cursor
let selectionCursor = -1;
let selectionDirection = 0;


const saveButton = ref<any>();
const qtRootHeight = ref('calc(100vh - 234px)');
let layoutResizeObserver: ResizeObserver | null = null;

function updateQtRootHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const used = (header?.offsetHeight ?? 58) + (footer?.offsetHeight ?? 176);
    qtRootHeight.value = `calc(100vh - ${Math.ceil(used)}px)`;
}

let qtAutosaveTimer: number | undefined;
watch(
    () => $1t.quickTag.value.track.isChanged(),
    (changed) => {
        if (!changed || !$1t.settings.value.quickTag.autosave) return;
        if (qtAutosaveTimer) window.clearTimeout(qtAutosaveTimer);
        qtAutosaveTimer = window.setTimeout(async () => {
            if ($1t.settings.value.quickTag.autosave && $1t.quickTag.value.track.isChanged()) {
                await $1t.saveQTTrack();
            }
        }, 450);
    },
);

function onBeforeUnloadSave() {
    if ($1t.settings.value.quickTag.autosave && $1t.quickTag.value.track.isChanged()) {
        $1t.saveQTTrack();
    }
}

onMounted(() => {
    window.addEventListener('beforeunload', onBeforeUnloadSave);
    updateQtRootHeight();
    layoutResizeObserver = new ResizeObserver(updateQtRootHeight);
    const header = document.querySelector('.q-header');
    const footer = document.querySelector('.q-footer');
    if (header) layoutResizeObserver.observe(header);
    if (footer) layoutResizeObserver.observe(footer);
    $1t.onQuickTagEvent = (action, data) => {
        switch (action) {
            // Save dialog
            case 'onUnsavedChanges':
                // Autosave enabled
                if ($1t.settings.value.quickTag.autosave) {
                    saveDialogCallback(true);
                    return;
                }

                saveDialog.value = true;
                setTimeout(() => {
                    saveButton.value?.$el.focus()
                }, 100);
                break;

            // Note tag updated
            case 'onNoteTag':
                noteDialog.value = true;
                break;

            // Change track position relatively
            case 'changeTrack':
                var offset = data.offset as number;
                // Get largest index from selected tracks
                var i = findIndex(offset > 0);
                // Load next track (clamped to list bounds for multi-track jumps)
                if (tracks.value.length > 0) {
                    if (i === -1) {
                        const initialIdx = offset > 0 ? Math.min(tracks.value.length - 1, offset - 1) : 0;
                        $1t.loadQTTrack(tracks.value[initialIdx], data.force??false);
                    } else {
                        const targetIdx = Math.max(0, Math.min(tracks.value.length - 1, i + offset));
                        if (targetIdx !== i) {
                            $1t.loadQTTrack(tracks.value[targetIdx], data.force??false);
                        }
                    }
                }
                break;

            // Add track to selection
            case 'addTrack':
                var offset = data.offset as number;
                
                // Update cursor
                if (offset == 0 || $1t.quickTag.value.track.tracks.length == 0) {
                    break;
                }
                if ($1t.quickTag.value.track.tracks.length == 1) {
                    selectionCursor = findIndex();
                }
                var i = selectionCursor;

                // Save directions and offsets to make the shift select working
                var normOffset = Math.min(Math.max(offset, -1), 1);
                if ($1t.quickTag.value.track.tracks.length > 1 && selectionDirection != 0 && selectionDirection != normOffset) {
                    offset = 0;
                }

                // Load next track
                if (i != -1 && (i + offset) != tracks.value.length && (i + offset) >= 0) {
                    // Save correct direction and offset
                    selectionCursor = i + offset;
                    selectionDirection = normOffset;

                    $1t.toggleQTTrack(tracks.value[i + offset]);
                }
                break;

            case 'focusSearch':
                break

            case 'quickTagLoad':
                if (isPlaylistLoaded.value) {
                    sortOption.value = '';
                    sortDescending.value = false;
                }
                if ($1t.pendingQuickTagTool && $1t.quickTag.value.tracks.length > 0 && !$1t.lock.value.locked) {
                    const pending = $1t.pendingQuickTagTool;
                    $1t.pendingQuickTagTool = null;
                    setTimeout(() => {
                        if (pending.tool === 'manual-tag') onManualTag(pending.paths);
                        else if (pending.tool === 'auto-rename') openAutoRenameDialog(pending.paths);
                        else if (pending.tool === 'loudness') openLoudnessDialog(pending.paths);
                        else if (pending.tool === 'convert') onConvertOrBatch(pending.paths);
                        else if (pending.tool === 'analyzer') openAnalyzerDialog(pending.paths);
                        else if (pending.tool === 'repair') openRepairDialog(pending.paths);
                    }, 60);
                }
                if (pendingRestorePaths.length > 0 && $1t.quickTag.value.tracks.length > 0 && !$1t.lock.value.locked) {
                    const restoreSet = new Set(pendingRestorePaths);
                    pendingRestorePaths = [];
                    const matched = $1t.quickTag.value.tracks.filter(t => restoreSet.has(t.path));
                    if (matched.length > 0) {
                        setTimeout(() => {
                            $1t.loadQTTrack(matched[0], true);
                            for (let i = 1; i < matched.length; i++) {
                                $1t.toggleQTTrack(matched[i]);
                            }
                        }, 50);
                        return;
                    }
                }
                if ($1t.settings.value.quickTag.trackIndex == -1 || $1t.quickTag.value.tracks.length == 0 || $1t.lock.value.locked) return;
                // Reload last opened track track
                setTimeout(() => {
                    $1t.loadQTTrack($1t.quickTag.value.tracks[$1t.settings.value.quickTag.trackIndex]);
                    $1t.settings.value.quickTag.trackIndex = -1;
                }, 50);

                break;

            case 'onDeleteTrack':
                // Confirm dialog
                $q.dialog({
                    title: t('qt.deleteTitle'),
                    message: t('qt.deleteMessage'),
                    persistent: false,
                    ok: {
                        color: 'red'                        
                    },
                    cancel: {
                        color: ''
                    }
                }).onOk(() => {
                    $1t.player.value.stop();
                    $1t.send('deleteFiles', { paths: $1t.quickTag.value.track.tracks.map(t => t.path) });
                    setTimeout(() => {
                        $1t.quickTag.value.track.removeAll();
                        $1t.loadQuickTag();
                    }, 50);
                });
                break;

            case 'quickTagSaved':
                filterTracks();
                break;

            // Manual tag trigger
            case 'onManualTag':
                onManualTag(data.path);
                return;
            case 'onEditTags':
                onEditTags(data.path);
                return;

            case 'generatePlaylist':
                generatePlaylist();
                break;
                
            default:
                console.log(`Unknown QT Event: ${action} ${data}`);
                break;
        }
    }

    // Restore sort state (keep unsorted order when a playlist is active)
    if (libraryState.tracks.length === 0 && !libraryState.loading) {
        registerLibraryEvents();
        loadAnalyzedPaths();
    }
    if (isPlaylistLoaded.value) {
        sortOption.value = '';
        sortDescending.value = false;
    } else {
        sortOption.value = $1t.settings.value.quickTag.sortOption || 'title';
        sortDescending.value = $1t.settings.value.quickTag.sortDescending === true;
    }

    // Load tracks only if not already loaded for the current folder or active playlist/saved collection
    if (!isSpecialCollection.value && $1t.settings.value.path && ($1t.quickTag.value.tracks.length === 0 || $1t.quickTag.value.loadedPath !== $1t.settings.value.path)) {
        $1t.loadQuickTag();
    } else if (isPlaylistLoaded.value && ($1t.quickTag.value.tracks.length === 0 || syncActivePlaylistWithState())) {
        if ($1t.quickTag.value.tracks.length === 0) refreshActivePlaylist();
    } else if ($1t.quickTag.value.tracks.length > 0) {
        filterTracks(true);
        setTimeout(() => {
            fixTracklistWidth(true);
            const savedIdx = $1t.quickTag.value.scrollIndex;
            if (savedIdx > 0 && virtualScrollRef.value?.scrollTo) {
                virtualScrollRef.value.scrollTo(savedIdx, 'start');
            } else if ($1t.quickTag.value.track.tracks.length > 0) {
                const idx = findIndex();
                if (idx >= 0) scrollToIndex(idx);
            }
        }, 80);
    }
});

onUnmounted(() => {
    if (qtAutosaveTimer) {
        window.clearTimeout(qtAutosaveTimer);
        qtAutosaveTimer = undefined;
    }
    window.removeEventListener('beforeunload', onBeforeUnloadSave);
    if ($1t.settings.value.quickTag.autosave && $1t.quickTag.value.track.isChanged()) {
        $1t.saveQTTrack();
    }
    if (tracklist.value) {
        $1t.quickTag.value.scrollTop = tracklist.value.scrollTop;
    }
    layoutResizeObserver?.disconnect();
    layoutResizeObserver = null;
    // Save track index if single
    if ($1t.quickTag.value.track.tracks.length == 1) {
        $1t.settings.value.quickTag.trackIndex = $1t.quickTag.value.tracks.findIndex((t) => $1t.quickTag.value.track.tracks[0].path == t.path);
    } else {
        $1t.settings.value.quickTag.trackIndex = -1;
    }

    // Save sorting
    $1t.settings.value.quickTag.sortOption = sortOption.value;
    $1t.settings.value.quickTag.sortDescending = sortDescending.value;

    // Unregister listener
    window.removeEventListener('resize', resizeListener);
    window.removeEventListener('panelresize', resizeListener);
});

/// Scroll to position
watch($1t.quickTag.value.track, () => {
    if ($1t.quickTag.value.track.tracks.length != 1) return;
    let index = tracks.value.findIndex((t) => $1t.quickTag.value.track.tracks[0].path == t.path);
    scrollToIndex(index);
});

</script>

<style lang='scss'>
.qt-tool-log {
    max-height: 160px;
    overflow-y: auto;
}
.tracklist {
    overflow-y: auto !important;
    overflow-x: auto !important;
}

.tracklist .q-virtual-scroll__content {
    min-width: 100%;
    width: max-content;
}

.qt-root {
    height: calc(100vh - 234px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}

.qt-fixed-section {
    flex-shrink: 0;
}

.qt-batch-bar {
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.04);
    border-radius: var(--radius-md);
}

.qt-filter-builder {
    flex-shrink: 0;
    max-height: 35vh;
    overflow-y: auto;
}

.qt-tracklist-flex {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    position: relative;
}

.qtbg-container {
    display: flex;
    flex-direction: column;
    justify-content: center;
    flex: 1 1 0;
    min-height: 0;
}

.keybind-icon {
    padding: 4px;
    border-radius: var(--radius-sm);
    background: #262828;
    margin-bottom: 4px;
    margin-left: 4px;
}

.bar-bg {
    background: #00ff00;
}

.show-link {
    color: gray;
    text-decoration-line: underline;
}
.show-link:hover {
    color: #f0f0f0;
    text-decoration-line: underline;
}


.qt-search-bar {
    background-color: transparent !important;
    background: transparent !important;
}

.qt-search-bar * {
    background-color: transparent !important;
    background: transparent !important;
}

.qt-pl-dragging {
    opacity: 0.45;
}
.qt-pl-drop-before {
    box-shadow: inset 0 2px 0 0 var(--q-primary);
}
.qt-pl-drop-after {
    box-shadow: inset 0 -2px 0 0 var(--q-primary);
}
.qt-pl-drag-ghost {
    position: fixed;
    z-index: 9999;
    pointer-events: none;
    background: #1b1e24;
    border: 1px solid var(--q-primary);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
}

</style>
