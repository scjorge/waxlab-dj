<template>
<div class="lib-page row no-wrap full-width" :style="{ height: libRootHeight }">
    <!-- LEFT PANEL: Library Roots & Exclusions -->
    <div class="lib-sidebar column bg-darker relative-position" :style="{ width: sidebarWidth + 'px' }">
        <div class="q-pa-sm" style="border-bottom: 1px solid rgba(255,255,255,0.06);">
            <div class="text-subtitle2 text-weight-bold text-primary row items-center q-gutter-xs">
                <q-icon name="mdi-bookshelf" size="18px" />
                <span>{{ t('library.title') }}</span>
            </div>
            <div class="text-caption text-grey-5">{{ t('library.subtitle') }}</div>
        </div>

        <q-scroll-area class="col">
            <div class="q-pa-sm q-pr-md column q-gutter-y-md">
                <!-- All Folders Filter Pill -->
                <div
                    class="lib-folder-item row items-center no-wrap justify-between q-px-sm q-py-xs rounded-borders cursor-pointer"
                    :class="{ 'lib-folder-active': !selectedRootFilter }"
                    @click="selectedRootFilter = null"
                >
                    <div class="row items-center no-wrap" style="min-width: 0;">
                        <q-icon name="mdi-folder-multiple-outline" size="16px" :color="!selectedRootFilter ? 'primary' : 'grey-4'" class="q-mr-xs" />
                        <span class="text-caption text-weight-medium ellipsis" :class="!selectedRootFilter ? 'text-primary' : 'text-grey-2'">
                            {{ t('library.allFolders') }}
                        </span>
                    </div>
                    <q-badge color="dark" text-color="grey-3" class="monospace">{{ state.totalCount }}</q-badge>
                </div>

                <!-- Library Roots -->
                <div>
                    <div class="row items-center justify-between q-mb-xs">
                        <span class="text-caption text-weight-bold text-grey-3 text-uppercase">{{ t('library.rootsTitle') }}</span>
                        <q-btn
                            outline dense no-caps size="xs" color="primary" icon="mdi-folder-plus-outline"
                            :label="t('library.addFolder')"
                            @click="openFolderPicker('root')"
                        />
                    </div>
                    <div v-if="libraryRoots.length === 0" class="text-caption text-grey-5 q-pa-xs rounded-borders" style="background: rgba(255,255,255,0.02);">
                        {{ t('library.emptyRoots') }}
                    </div>
                    <div v-else class="q-gutter-y-xs">
                        <div
                            v-for="r in libraryRoots"
                            :key="r"
                            class="lib-folder-item q-px-xs q-py-xs rounded-borders cursor-pointer"
                            :class="{ 'lib-folder-active': selectedRootFilter === r }"
                            @click="selectedRootFilter = selectedRootFilter === r ? null : r"
                        >
                            <div class="row items-center no-wrap">
                                <q-icon name="mdi-folder-music" size="15px" :color="selectedRootFilter === r ? 'primary' : 'teal-3'" class="q-mr-xs" />
                                <div class="col ellipsis text-caption text-weight-medium text-grey-2" style="min-width: 0;">
                                    {{ folderLabel(r) }}
                                    <q-tooltip>{{ r }}</q-tooltip>
                                </div>
                                <q-btn
                                    flat round dense size="xs" icon="mdi-close" color="grey-5"
                                    @click.stop="onRemoveRoot(r)"
                                >
                                    <q-tooltip>{{ t('library.removeRoot') }}</q-tooltip>
                                </q-btn>
                            </div>
                            <div class="row items-center justify-between q-mt-xs q-pl-md" @click.stop>
                                <span class="text-caption text-grey-5 monospace" style="font-size: 11px;">
                                    {{ rootStatsMap[r]?.total ?? 0 }} {{ t('library.tracksCount') }}
                                    <span v-if="(rootStatsMap[r]?.total ?? 0) > 0" class="text-teal-3">
                                        ({{ rootStatsMap[r]?.analyzed ?? 0 }})
                                    </span>
                                </span>
                                <div class="row no-wrap items-center q-gutter-xs">
                                    <q-btn flat round dense size="xs" icon="mdi-tag-multiple" color="primary" @click="openFolderInTag(r)">
                                        <q-tooltip>{{ t('library.openInTag') }}</q-tooltip>
                                    </q-btn>
                                    <q-btn flat round dense size="xs" icon="mdi-folder-open-outline" color="grey-4" @click="openFolderInExplorer(r)">
                                        <q-tooltip>{{ t('library.openInExplorer') }}</q-tooltip>
                                    </q-btn>
                                    <q-btn flat round dense size="xs" icon="mdi-waveform" color="amber-4" @click="analyzeFolder(r)">
                                        <q-tooltip>{{ t('library.analyzeFolder') }}</q-tooltip>
                                    </q-btn>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Excluded Folders -->
                <div>
                    <div class="row items-center justify-between q-mb-xs">
                        <span class="text-caption text-weight-bold text-grey-4 text-uppercase">{{ t('library.excludedTitle') }}</span>
                        <q-btn
                            flat dense no-caps size="xs" color="amber-4" icon="mdi-folder-remove-outline"
                            :label="t('library.addExcluded')"
                            @click="openFolderPicker('exclude')"
                        />
                    </div>
                    <div v-if="libraryExcluded.length === 0" class="text-caption text-grey-6 q-px-xs">
                        {{ t('library.noExcluded') }}
                    </div>
                    <div v-else class="q-gutter-y-xs">
                        <div
                            v-for="ex in libraryExcluded"
                            :key="ex"
                            class="lib-folder-item row items-center no-wrap q-px-xs q-py-xs rounded-borders"
                        >
                            <q-icon name="mdi-folder-off-outline" size="15px" color="amber-5" class="q-mr-xs" />
                            <div class="col ellipsis text-caption text-grey-4" style="min-width: 0;">
                                {{ folderLabel(ex) }}
                                <q-tooltip>{{ ex }}</q-tooltip>
                            </div>
                            <q-btn
                                flat round dense size="xs" icon="mdi-close" color="grey-5"
                                @click="removeLibraryExclusion(ex)"
                            >
                                <q-tooltip>{{ t('library.removeExcluded') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </div>
                </div>

                <q-separator dark />

                <!-- Sync / Scan Action -->
                <q-btn
                    color="primary"
                    text-color="black"
                    icon="mdi-sync"
                    :label="state.scanning ? t('library.scanning') : t('library.scan')"
                    class="full-width text-weight-bold"
                    no-caps
                    :loading="state.scanning"
                    :disable="libraryRoots.length === 0"
                    @click="syncLibrarySettingsAndScan(true)"
                />
            </div>
        </q-scroll-area>

        <div class="lib-resizer" @mousedown.prevent="startSidebarResize"></div>
    </div>

    <!-- MAIN CONTENT: Consolidated Library Tracks (Playlists Table Layout) -->
    <div class="col column lib-main">
        <!-- Row 1: Title & Stats; Row 2 (Left): Search, Grouped Filter Icon, Columns Icon, Unanalyzed Toggle, Refresh -->
        <div class="column q-pa-sm lib-toolbar q-gutter-y-xs">
            <div class="row items-center justify-between">
                <div class="row items-center q-gutter-sm">
                    <q-icon name="mdi-music-box-multiple-outline" size="22px" color="primary" />
                    <div>
                        <div class="row items-center q-gutter-xs">
                            <span class="text-subtitle1 text-weight-bold text-grey-1">{{ t('library.title') }}</span>
                            <q-chip
                                v-if="selectedRootFilter"
                                dense
                                removable
                                color="teal-9"
                                text-color="white"
                                icon="mdi-folder-music"
                                @remove="selectedRootFilter = null"
                            >
                                {{ folderLabel(selectedRootFilter) }}
                            </q-chip>
                        </div>
                        <div class="text-caption text-grey-5">
                            <span class="text-primary text-weight-bold">{{ state.totalCount }}</span> {{ t('library.tracksCount') }}
                            • <span class="text-teal-3">{{ state.analyzedCount }}</span> {{ t('library.analyzedCount') }}
                            <span v-if="filteredTracks.length !== state.totalCount" class="text-grey-4">
                                • <span class="text-white">{{ filteredTracks.length }}</span> {{ t('library.showingCount') }}
                            </span>
                        </div>
                    </div>
                </div>

                <div v-if="selectedRootFilter" class="row items-center q-gutter-xs">
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-tag-multiple"
                        :label="t('library.openInTag')"
                        @click="openFolderInTag(selectedRootFilter)"
                    />
                </div>
            </div>

            <!-- Row 2 (Left-aligned): Filter, Grouped Filter (same as Tag), Columns config, Unanalyzed only, Refresh -->
            <div class="row items-center q-gutter-xs">
                <q-input
                    v-model="state.searchQuery"
                    dense
                    outlined
                    dark
                    clearable
                    :placeholder="t('library.searchPlaceholder')"
                    style="width: 270px;"
                    @keydown.esc.stop.prevent="clearLibSearch"
                >
                    <template #prepend><q-icon name="mdi-magnify" size="xs" /></template>
                </q-input>

                <!-- Grouped filter icon (exact same as Tag) -->
                <q-btn
                    dense
                    flat
                    round
                    icon="mdi-filter-variant"
                    :color="showFilterBuilder || activeRuleCount > 0 ? 'primary' : 'grey-4'"
                    @click="showFilterBuilder = !showFilterBuilder"
                >
                    <q-badge v-if="activeRuleCount > 0" color="primary" text-color="black" floating>{{ activeRuleCount }}</q-badge>
                    <q-tooltip>Column & grouped filters</q-tooltip>
                </q-btn>

                <!-- Columns picker / reorder -->
                <q-btn dense flat round icon="mdi-view-column-outline" color="grey-4">
                    <q-tooltip>Colunas (mostrar, ocultar e reordenar)</q-tooltip>
                    <q-menu dark anchor="bottom left" self="top left">
                        <div class="bg-darker text-grey-2 q-pa-sm" style="width: 260px; border: 1px solid rgba(255,255,255,0.1);">
                            <div class="row items-center justify-between q-mb-xs">
                                <span class="text-caption text-weight-bold text-primary text-uppercase">Colunas</span>
                                <q-btn flat dense no-caps size="xs" color="grey-4" label="Restaurar" @click="resetColumns" />
                            </div>
                            <q-list dense>
                                <q-item v-for="(col, ci) in columns" :key="col.id" dense class="q-px-xs">
                                    <q-item-section side style="padding-right: 4px;">
                                        <q-checkbox v-model="col.visible" dense dark color="primary" @update:model-value="saveColumns" />
                                    </q-item-section>
                                    <q-item-section class="text-caption">{{ col.label }}</q-item-section>
                                    <q-item-section side>
                                        <div class="row no-wrap">
                                            <q-btn flat round dense size="xs" icon="mdi-arrow-up" color="grey-4" :disable="ci === 0" @click="moveColumn(ci, -1)" />
                                            <q-btn flat round dense size="xs" icon="mdi-arrow-down" color="grey-4" :disable="ci === columns.length - 1" @click="moveColumn(ci, 1)" />
                                        </div>
                                    </q-item-section>
                                </q-item>
                            </q-list>
                        </div>
                    </q-menu>
                </q-btn>

                <q-toggle
                    v-model="state.onlyUnanalyzed"
                    dense
                    color="amber-5"
                    :label="t('library.onlyUnanalyzed')"
                    class="text-caption q-ml-xs"
                />

                <q-btn flat round dense icon="mdi-refresh" color="grey-4" :loading="state.loading" @click="loadLibraryTracks()">
                    <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
                </q-btn>
            </div>

            <!-- Grouped column filters (EXACT same builder as QuickTag.vue) -->
            <div v-if="showFilterBuilder" class="q-mt-xs q-pa-sm bg-dark rounded-borders" style="border: 1px solid rgba(255,255,255,0.12);">
                <div class="row items-center justify-between q-mb-xs">
                    <div class="row items-center q-gutter-xs">
                        <span class="text-caption text-bold text-primary">GROUPED FILTERS</span>
                        <q-btn-toggle
                            v-if="filterGroups.length > 1"
                            v-model="groupCombinator"
                            dense
                            no-caps
                            unelevated
                            size="xs"
                            toggle-color="primary"
                            toggle-text-color="black"
                            color="grey-9"
                            text-color="grey-4"
                            :options="[{ label: 'Match ANY group (OR)', value: 'or' }, { label: 'Match ALL groups (AND)', value: 'and' }]"
                        />
                    </div>
                    <div class="row items-center q-gutter-xs">
                        <q-btn dense flat size="xs" color="primary" icon="mdi-plus" label="Add Group" @click="addFilterGroup()" />
                        <q-btn v-if="filterGroups.length > 0" dense flat size="xs" color="grey-5" icon="mdi-close" label="Clear" @click="clearFilterGroups()" />
                    </div>
                </div>

                <div v-for="(group, gi) in filterGroups" :key="gi" class="q-pa-xs q-mb-xs bg-darker rounded-borders" style="border: 1px solid rgba(255,255,255,0.08);">
                    <div class="row items-center justify-between q-mb-xs q-px-xs">
                        <div class="row items-center q-gutter-xs">
                            <span class="text-caption text-grey-5">Group {{ gi + 1 }}</span>
                            <q-btn-toggle
                                v-if="group.rules.length > 1"
                                v-model="group.match"
                                dense
                                no-caps
                                unelevated
                                size="xs"
                                toggle-color="primary"
                                toggle-text-color="black"
                                color="grey-9"
                                text-color="grey-4"
                                :options="[{ label: 'ALL (AND)', value: 'and' }, { label: 'ANY (OR)', value: 'or' }]"
                            />
                        </div>
                        <div class="row items-center q-gutter-xs">
                            <q-btn dense flat size="xs" color="primary" icon="mdi-plus" label="Rule" @click="addFilterRule(gi)" />
                            <q-btn dense flat round size="xs" color="red-4" icon="mdi-delete-outline" @click="removeFilterGroup(gi)" />
                        </div>
                    </div>

                    <div v-for="(rule, ri) in group.rules" :key="ri" class="row items-center q-gutter-xs q-mb-xs q-px-xs no-wrap">
                        <q-select
                            dense
                            filled
                            emit-value
                            map-options
                            v-model="rule.column"
                            :options="filterColumnOptions"
                            style="min-width: 150px;"
                        />
                        <q-select
                            dense
                            filled
                            emit-value
                            map-options
                            v-model="rule.op"
                            :options="FILTER_OPERATORS"
                            style="min-width: 135px;"
                        />
                        <q-input
                            v-if="rule.op !== 'empty' && rule.op !== 'not_empty'"
                            dense
                            filled
                            v-model="rule.value"
                            :placeholder="rule.op === 'between' ? 'min - max (e.g. 120 - 130)' : 'Value...'"
                            class="col"
                        />
                        <q-btn dense flat round size="xs" color="grey-5" icon="mdi-close" @click="removeFilterRule(gi, ri)" />
                    </div>
                </div>
            </div>
        </div>

        <!-- Per-folder / per-stage Scan Progress Banner (Detailed) -->
        <div v-if="state.scanning" class="q-mx-sm q-mt-xs q-px-sm q-py-xs rounded-borders" style="background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.08);">
            <div class="row items-center justify-between text-caption text-grey-4 q-mb-xs no-wrap">
                <div class="row items-center no-wrap ellipsis" style="min-width: 0;">
                    <q-spinner-dots v-if="state.scanProgress.stage === 'scanning'" size="14px" color="primary" class="q-mr-xs" />
                    <q-icon v-else name="mdi-database-import-outline" size="14px" class="q-mr-xs text-primary" />
                    <span class="text-primary text-weight-bold q-mr-xs">
                        {{ state.scanProgress.stage === 'scanning' ? 'Etapa 1/2 · Descobrindo arquivos:' : `Etapa 2/2 · Indexando (${state.scanProgress.folderIndex}/${state.scanProgress.totalFolders}):` }}
                    </span>
                    <span class="text-weight-medium text-grey-2 ellipsis">
                        {{ folderLabel(state.scanProgress.currentSubdir || state.scanProgress.folder) }}
                    </span>
                    <q-tooltip>{{ state.scanProgress.currentSubdir || state.scanProgress.folder }}</q-tooltip>
                </div>
                <div class="row items-center no-wrap q-gutter-xs" style="flex-shrink: 0;">
                    <span class="monospace text-primary">
                        <template v-if="state.scanProgress.stage === 'scanning'">
                            {{ state.scanProgress.dirsScanned }} pastas · {{ state.scanProgress.total }} faixas
                        </template>
                        <template v-else>
                            {{ state.scanProgress.loaded }} / {{ state.scanProgress.total }}
                            <span v-if="state.scanProgress.total > 0">
                                ({{ Math.round((state.scanProgress.loaded / state.scanProgress.total) * 100) }}%)
                            </span>
                            <span v-if="state.scanProgress.added > 0" class="text-teal-3 q-ml-xs">+{{ state.scanProgress.added }}</span>
                        </template>
                    </span>
                    <q-btn flat dense no-caps size="xs" color="red" icon="mdi-close" :label="t('common.cancel')" @click="cancelLibraryScan" />
                </div>
            </div>
            <q-linear-progress
                :indeterminate="state.scanProgress.stage === 'scanning'"
                :value="state.scanProgress.total > 0 ? state.scanProgress.loaded / state.scanProgress.total : 0"
                color="primary"
                size="4px"
                rounded
            />
        </div>

        <!-- Active Tag Scan Jobs (shown so user knows if Tag is already scanning a folder) -->
        <div
            v-for="job in $1t.quickTag.value.loadJobs"
            :key="'lib-qt-' + job.jobId"
            class="q-mx-sm q-mt-xs q-px-sm q-py-xs rounded-borders row items-center justify-between text-caption text-grey-3"
            style="background: rgba(255, 193, 7, 0.08); border: 1px solid rgba(255, 193, 7, 0.3);"
        >
            <div class="row items-center no-wrap ellipsis" style="min-width: 0;">
                <q-spinner-dots size="14px" color="amber-4" class="q-mr-xs" />
                <span class="text-amber-4 text-weight-bold q-mr-xs">Tag:</span>
                <span class="ellipsis">{{ job.folderName }}</span>
                <span class="q-ml-xs text-grey-4 monospace" v-if="job.total > 0">({{ job.loaded }}/{{ job.total }})</span>
            </div>
        </div>

        <q-banner v-if="state.error" dense class="bg-red-10 text-white q-px-md q-py-xs">
            {{ state.error }}
        </q-banner>

        <div v-if="state.loading" class="col row flex-center">
            <q-circular-progress indeterminate color="primary" size="40px" />
        </div>
        <div v-else-if="libraryRoots.length === 0" class="col column flex-center text-grey-5 q-pa-xl">
            <q-icon name="mdi-folder-music-outline" size="56px" class="q-mb-sm text-grey-7" />
            <div class="text-body1 text-center q-mb-md" style="max-width: 440px;">{{ t('library.emptyRoots') }}</div>
            <q-btn
                color="primary" text-color="black" no-caps icon="mdi-folder-plus-outline"
                :label="t('library.addFolder')"
                @click="openFolderPicker('root')"
            />
        </div>
        <div v-else-if="filteredTracks.length === 0" class="col column flex-center text-grey-5 q-pa-xl">
            <q-icon name="mdi-music-off" size="52px" class="q-mb-sm text-grey-7" />
            <div class="text-body1 text-center q-mb-sm">{{ t('library.emptyTracks') }}</div>
            <q-btn
                outline color="primary" no-caps icon="mdi-sync"
                :label="t('library.scan')"
                @click="syncLibrarySettingsAndScan(true)"
            />
        </div>

        <!-- Track Table (Playlists layout + customizable/resizable/reorderable columns) -->
        <q-virtual-scroll
            v-else
            ref="libScrollRef"
            type="table"
            dense
            flat
            dark
            class="col bg-transparent lib-table"
            :items="filteredTracks"
            :virtual-scroll-item-size="36"
            :virtual-scroll-sticky-size-start="32"
        >
            <template v-slot:before>
                <thead class="text-left">
                    <tr class="text-grey-5">
                        <th class="text-left" style="width: 36px;"></th>
                        <th class="text-left" style="width: 44px;">#</th>
                        <th class="text-center lib-th-sortable" style="width: 82px;" @click="toggleSort('status')">
                            <span>Status</span>
                            <q-icon v-if="sortBy === 'status'" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                        </th>
                        <th
                            v-for="col in visibleColumns"
                            :key="col.id"
                            class="lib-th-resizable lib-th-sortable"
                            :class="col.align === 'right' ? 'text-right' : col.align === 'center' ? 'text-center' : 'text-left'"
                            :style="{ width: col.width + 'px' }"
                            @click="toggleSort(col.id)"
                        >
                            <span class="ellipsis">{{ col.label }}</span>
                            <q-icon v-if="sortBy === col.id" :name="sortDir === 'asc' ? 'mdi-arrow-up' : 'mdi-arrow-down'" size="12px" color="primary" class="q-ml-xs" />
                            <div class="lib-col-resizer" @click.stop @mousedown.stop.prevent="startColResize(col.id, $event)"></div>
                        </th>
                        <th class="text-right" style="width: 84px;"></th>
                    </tr>
                </thead>
            </template>
            <template v-slot="{ item, index }">
                <tr
                    :key="item.trackId"
                    :data-lib-idx="index"
                    class="lib-track-row"
                    :class="{
                        'track-missing': !item.available,
                        'track-playing': $1t.player.value.path === item.path,
                        'track-focused': focusedIndex === index,
                    }"
                    @click="focusedIndex = index"
                    @dblclick="item.available && playTrackNow(item.path)"
                >
                    <td>
                        <q-btn
                            flat round dense size="xs"
                            :icon="$1t.player.value.path === item.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                            :color="$1t.player.value.path === item.path ? 'primary' : 'grey-4'"
                            :disable="!item.available"
                            @click.stop="togglePlay(item.path)"
                        />
                    </td>
                    <td class="text-grey-5 text-caption monospace">{{ index + 1 }}</td>
                    <td class="text-center">
                        <q-badge
                            :color="item.analyzed ? 'teal-9' : 'grey-9'"
                            :text-color="item.analyzed ? 'teal-2' : 'grey-4'"
                            style="font-size: 10px;"
                        >
                            {{ item.analyzed ? t('library.analyzedBadge') : t('library.unanalyzedBadge') }}
                        </q-badge>
                    </td>

                    <td
                        v-for="col in visibleColumns"
                        :key="col.id"
                        :class="col.align === 'right' ? 'text-right' : col.align === 'center' ? 'text-center' : 'text-left'"
                    >
                        <template v-if="col.id === 'title'">
                            <div class="row items-center no-wrap" style="gap: 8px; min-width: 0;">
                                <img
                                    class="lib-art"
                                    loading="lazy"
                                    draggable="false"
                                    :src="artUrl(item.path)"
                                    @error="onArtError"
                                />
                                <div class="ellipsis" :class="$1t.player.value.path === item.path ? 'text-primary text-weight-medium' : 'text-grey-2'">
                                    {{ item.title || item.filename }}
                                </div>
                            </div>
                        </template>
                        <template v-else-if="col.id === 'artist'">
                            <div class="text-grey-4 ellipsis">{{ item.artist || '—' }}</div>
                        </template>
                        <template v-else-if="col.id === 'genre'">
                            <div class="text-grey-5 ellipsis">{{ item.genre || '—' }}</div>
                        </template>
                        <template v-else-if="col.id === 'bpm'">
                            <span class="text-amber-4 monospace text-caption">{{ item.bpm ? Math.round(item.bpm) : '—' }}</span>
                        </template>
                        <template v-else-if="col.id === 'key'">
                            <span class="text-pink-4 monospace text-caption">{{ item.key || '—' }}</span>
                        </template>
                        <template v-else-if="col.id === 'energy'">
                            <span class="text-purple-4 monospace text-caption">{{ item.energy != null ? `E${Math.round(item.energy * 100)}` : '—' }}</span>
                        </template>
                        <template v-else-if="col.id === 'duration'">
                            <span class="text-grey-4 monospace text-caption">{{ fmtDuration(item.durationSec) }}</span>
                        </template>
                        <template v-else-if="col.id === 'filename'">
                            <div class="text-grey-4 ellipsis text-caption">{{ item.filename }}</div>
                        </template>
                        <template v-else-if="col.id === 'format'">
                            <span class="text-grey-4 monospace text-caption">{{ (item.path.split('.').pop() || '').toUpperCase() || '—' }}</span>
                        </template>
                        <template v-else-if="col.id === 'path'">
                            <div class="text-grey-5 ellipsis text-caption monospace">{{ item.path }}<q-tooltip>{{ item.path }}</q-tooltip></div>
                        </template>
                        <template v-else>
                            <span class="text-grey-6 text-caption">—</span>
                        </template>
                    </td>

                    <td class="text-right" @click.stop>
                        <div class="row no-wrap items-center justify-end q-gutter-xs">
                            <q-btn flat dense round size="xs" icon="mdi-tag-outline" color="grey-4" @click="openInTag(item.path)">
                                <q-tooltip>{{ t('library.openInTag') }}</q-tooltip>
                            </q-btn>
                            <q-btn flat dense round size="xs" icon="mdi-playlist-plus" color="grey-4">
                                <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                                <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, [item.path])" />
                            </q-btn>
                        </div>
                    </td>

                    <QuickTagContextMenu
                        :path="item.path"
                        @manual-tag="onCtxManualTag(item.path)"
                        @auto-rename="onCtxTool('/renamer', 'renamer', item.path)"
                        @loudness="onCtxTool('/loudness', 'loudness', item.path)"
                        @convert="onCtxTool('/converter', 'converter', item.path)"
                        @analyzer="onCtxTool('/analyzer', 'analyzer', item.path, { tab: 'run' })"
                        @edit-tags="openTagEditor(item.path)"
                        @spectrogram="openInTag(item.path)"
                        @similar="openSimilarDialog(item.path)"
                    />
                </tr>
            </template>
        </q-virtual-scroll>
    </div>

    <!-- Tag Editor & Similar Tracks Dialogs -->
    <TagEditorDialog :path="editTagsPath" @exit="editTagsPath = undefined" />
    <SimilarTracksDialog v-model="similarDialog" :track-path="similarTrackPath" />

    <!-- Folder Picker Modal (uses our own Explorer) -->
    <q-dialog v-model="folderPickerOpen">
        <q-card class="bg-dark text-grey-2" style="width: 660px; max-width: 94vw; border: 1px solid rgba(255,255,255,0.1);">
            <q-card-section class="row items-center justify-between q-py-sm" style="border-bottom: 1px solid rgba(255,255,255,0.08);">
                <div class="text-subtitle2 text-weight-bold text-primary">
                    {{ folderPickerMode === 'root' ? t('library.addFolder') : t('library.addExcluded') }}
                </div>
                <q-btn flat round dense icon="mdi-close" color="grey-5" v-close-popup />
            </q-card-section>
            <q-card-section>
                <ToolInputExplorer
                    v-model="pickedFolder"
                    :folders-only="true"
                    :label="folderPickerMode === 'root' ? t('library.addFolder') : t('library.addExcluded')"
                />
            </q-card-section>
            <q-card-actions align="right" class="q-px-md q-pb-md">
                <q-btn flat no-caps color="grey-4" :label="t('common.cancel')" v-close-popup />
                <q-btn
                    unelevated no-caps color="primary" text-color="black"
                    :label="t('common.confirm')"
                    :disable="!pickedFolder.trim()"
                    @click="confirmFolderPick"
                />
            </q-card-actions>
        </q-card>
    </q-dialog>
</div>
</template>

<script lang="ts" setup>
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { QVirtualScroll } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { explorerState } from '../scripts/explorer';
import { httpUrl } from '../scripts/utils';
import { PLACEHOLDER_IMG } from '../scripts/quicktag';
import {
    addLibraryExclusion,
    addLibraryRoot,
    cancelLibraryScan,
    libraryState,
    LibraryTrackItem,
    loadLibraryTracks,
    registerLibraryEvents,
    removeLibraryExclusion,
    removeLibraryRoot,
    syncLibrarySettingsAndScan,
} from '../scripts/library';
import PlaylistAddMenu from '../components/PlaylistAddMenu.vue';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';
import QuickTagContextMenu from '../components/QuickTagContextMenu.vue';
import TagEditorDialog from '../components/TagEditorDialog.vue';
import SimilarTracksDialog from '../components/SimilarTracksDialog.vue';
import { playbackOpt } from '../scripts/playbackOptions';

const $1t = get1t();
const router = useRouter();
const { t } = useI18n();

const state = libraryState;
const focusedIndex = ref(-1);
const libRootHeight = ref('calc(100vh - 150px)');
const libScrollRef = ref<InstanceType<typeof QVirtualScroll> | null>(null);
const selectedRootFilter = ref<string | null>(null);
const showFilterBuilder = ref(false);

// Customizable columns (same options as Tag, add/remove, reorder, resize)
type LibColId =
    | 'title' | 'artist' | 'mood' | 'energy' | 'genre' | 'year' | 'bpm' | 'key'
    | 'album' | 'albumArtist' | 'label' | 'trackNumber' | 'composer' | 'remixer'
    | 'grouping' | 'comment' | 'isrc' | 'copyright' | 'filename' | 'format'
    | 'duration' | 'bitrate' | 'sampleRate' | 'bitDepth' | 'channels' | 'fileSize'
    | 'modifiedAt' | 'path' | 'status';

interface LibColumn {
    id: LibColId;
    label: string;
    width: number;
    visible: boolean;
    align: 'left' | 'center' | 'right';
}

const DEFAULT_COLUMNS: LibColumn[] = [
    { id: 'title', label: 'Title', width: 260, visible: true, align: 'left' },
    { id: 'artist', label: 'Artist', width: 185, visible: true, align: 'left' },
    { id: 'genre', label: 'Genre', width: 140, visible: true, align: 'left' },
    { id: 'bpm', label: 'BPM', width: 68, visible: true, align: 'right' },
    { id: 'key', label: 'Key', width: 62, visible: true, align: 'center' },
    { id: 'energy', label: 'Energy', width: 72, visible: true, align: 'center' },
    { id: 'mood', label: 'Mood', width: 110, visible: false, align: 'left' },
    { id: 'year', label: 'Year', width: 68, visible: false, align: 'center' },
    { id: 'album', label: 'Album', width: 160, visible: false, align: 'left' },
    { id: 'albumArtist', label: 'Album Artist', width: 150, visible: false, align: 'left' },
    { id: 'label', label: 'Label', width: 140, visible: false, align: 'left' },
    { id: 'trackNumber', label: 'Track #', width: 70, visible: false, align: 'center' },
    { id: 'composer', label: 'Composer', width: 140, visible: false, align: 'left' },
    { id: 'remixer', label: 'Remixer', width: 140, visible: false, align: 'left' },
    { id: 'grouping', label: 'Grouping', width: 120, visible: false, align: 'left' },
    { id: 'comment', label: 'Comment', width: 160, visible: false, align: 'left' },
    { id: 'isrc', label: 'ISRC', width: 120, visible: false, align: 'left' },
    { id: 'copyright', label: 'Copyright', width: 140, visible: false, align: 'left' },
    { id: 'filename', label: 'Filename', width: 200, visible: false, align: 'left' },
    { id: 'format', label: 'Format', width: 74, visible: false, align: 'center' },
    { id: 'duration', label: 'Duration', width: 74, visible: false, align: 'right' },
    { id: 'bitrate', label: 'Bitrate', width: 84, visible: false, align: 'right' },
    { id: 'sampleRate', label: 'Sample Rate', width: 92, visible: false, align: 'right' },
    { id: 'bitDepth', label: 'Bit Depth', width: 80, visible: false, align: 'right' },
    { id: 'channels', label: 'Channels', width: 80, visible: false, align: 'center' },
    { id: 'fileSize', label: 'File Size', width: 84, visible: false, align: 'right' },
    { id: 'modifiedAt', label: 'Modified', width: 120, visible: false, align: 'right' },
    { id: 'path', label: 'Path', width: 240, visible: false, align: 'left' },
];

const LIB_COLS_KEY = 'waxlab_lib_columns_v2';
function loadColumns(): LibColumn[] {
    try {
        const raw = localStorage.getItem(LIB_COLS_KEY);
        if (raw) {
            const parsed = JSON.parse(raw) as LibColumn[];
            if (Array.isArray(parsed) && parsed.length > 0) {
                const byId = new Map(DEFAULT_COLUMNS.map(c => [c.id, c]));
                const valid = parsed.filter(c => byId.has(c.id)).map(c => ({ ...byId.get(c.id)!, ...c }));
                for (const def of DEFAULT_COLUMNS) {
                    if (!valid.some(v => v.id === def.id)) valid.push({ ...def });
                }
                return valid;
            }
        }
    } catch {}
    return DEFAULT_COLUMNS.map(c => ({ ...c }));
}

const columns = ref<LibColumn[]>(loadColumns());
const visibleColumns = computed(() => columns.value.filter(c => c.visible));

function saveColumns() {
    try { localStorage.setItem(LIB_COLS_KEY, JSON.stringify(columns.value)); } catch {}
}

function moveColumn(idx: number, delta: number) {
    const target = idx + delta;
    if (target < 0 || target >= columns.value.length) return;
    const arr = [...columns.value];
    const [moved] = arr.splice(idx, 1);
    arr.splice(target, 0, moved);
    columns.value = arr;
    saveColumns();
}

function resetColumns() {
    columns.value = DEFAULT_COLUMNS.map(c => ({ ...c }));
    saveColumns();
}

function startColResize(colId: LibColId, e: MouseEvent) {
    const col = columns.value.find(c => c.id === colId);
    if (!col) return;
    const startX = e.clientX;
    const startW = col.width;
    const onMove = (ev: MouseEvent) => {
        col.width = Math.max(48, Math.min(600, startW + (ev.clientX - startX)));
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        saveColumns();
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const sortBy = ref<LibColId>('artist');
const sortDir = ref<'asc' | 'desc'>('asc');

function toggleSort(col: LibColId) {
    if (sortBy.value === col) {
        sortDir.value = sortDir.value === 'asc' ? 'desc' : 'asc';
    } else {
        sortBy.value = col;
        sortDir.value = 'asc';
    }
}

// Grouped Column Filters (exact same logic as QuickTag.vue)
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

const FILTER_OPERATORS: { label: string; value: FilterOp }[] = [
    { label: 'contains', value: 'contains' },
    { label: 'not contains', value: 'not_contains' },
    { label: 'equals', value: 'equals' },
    { label: 'not equals', value: 'not_equals' },
    { label: 'is empty', value: 'empty' },
    { label: 'is not empty', value: 'not_empty' },
    { label: '> greater than', value: 'gt' },
    { label: '< less than', value: 'lt' },
    { label: 'between', value: 'between' },
];

const filterColumnOptions = [
    { label: 'Title', value: 'title' },
    { label: 'Artist', value: 'artist' },
    { label: 'Genre', value: 'genre' },
    { label: 'BPM', value: 'bpm' },
    { label: 'Key', value: 'key' },
    { label: 'Energy', value: 'energy' },
    { label: 'Status', value: 'status' },
    { label: 'Path', value: 'path' },
];

const groupCombinator = ref<'and' | 'or'>('and');
const filterGroups = ref<FilterGroup[]>([
    { match: 'and', rules: [{ column: 'genre', op: 'contains', value: '' }] },
]);

const activeRuleCount = computed(() =>
    filterGroups.value.reduce((acc, g) =>
        acc + g.rules.filter(r => r.op === 'empty' || r.op === 'not_empty' || r.value.trim() !== '').length, 0),
);

function addFilterGroup() {
    filterGroups.value.push({ match: 'and', rules: [{ column: 'title', op: 'contains', value: '' }] });
}
function removeFilterGroup(gi: number) {
    filterGroups.value.splice(gi, 1);
}
function addFilterRule(gi: number) {
    filterGroups.value[gi].rules.push({ column: 'title', op: 'contains', value: '' });
}
function removeFilterRule(gi: number, ri: number) {
    filterGroups.value[gi].rules.splice(ri, 1);
    if (filterGroups.value[gi].rules.length === 0) {
        filterGroups.value.splice(gi, 1);
    }
}
function clearFilterGroups() {
    filterGroups.value = [{ match: 'and', rules: [{ column: 'genre', op: 'contains', value: '' }] }];
}

function getLibColumnValue(item: LibraryTrackItem, col: string): { text: string; num?: number } {
    switch (col) {
        case 'title': return { text: item.title || item.filename || '' };
        case 'artist': return { text: item.artist || '' };
        case 'genre': return { text: item.genre || '' };
        case 'bpm': return { text: item.bpm ? String(Math.round(item.bpm)) : '', num: item.bpm ?? undefined };
        case 'key': return { text: item.key || '' };
        case 'energy': return { text: item.energy != null ? String(Math.round(item.energy * 100)) : '', num: item.energy != null ? Math.round(item.energy * 100) : undefined };
        case 'status': return { text: item.analyzed ? t('library.analyzedBadge') : t('library.unanalyzedBadge') };
        case 'path': return { text: item.path || '' };
        default: return { text: '' };
    }
}

function matchRule(item: LibraryTrackItem, rule: FilterRule): boolean {
    const val = rule.value.trim();
    if (rule.op !== 'empty' && rule.op !== 'not_empty' && val === '') return true;
    const { text, num } = getLibColumnValue(item, rule.column);
    const lowerText = text.toLowerCase();
    const lowerVal = val.toLowerCase();

    switch (rule.op) {
        case 'empty': return text.trim() === '';
        case 'not_empty': return text.trim() !== '';
        case 'contains': return lowerText.includes(lowerVal);
        case 'not_contains': return !lowerText.includes(lowerVal);
        case 'equals': return lowerText === lowerVal;
        case 'not_equals': return lowerText !== lowerVal;
        case 'gt': {
            const target = parseFloat(val);
            if (isNaN(target)) return true;
            const n = num ?? parseFloat(text);
            return !isNaN(n) && n > target;
        }
        case 'lt': {
            const target = parseFloat(val);
            if (isNaN(target)) return true;
            const n = num ?? parseFloat(text);
            return !isNaN(n) && n < target;
        }
        case 'between': {
            const parts = val.split(/[-–,]+/).map(s => parseFloat(s.trim()));
            if (parts.length < 2 || isNaN(parts[0]) || isNaN(parts[1])) return true;
            const n = num ?? parseFloat(text);
            const lo = Math.min(parts[0], parts[1]);
            const hi = Math.max(parts[0], parts[1]);
            return !isNaN(n) && n >= lo && n <= hi;
        }
        default: return true;
    }
}

function matchGroups(item: LibraryTrackItem): boolean {
    if (activeRuleCount.value === 0) return true;
    const activeGroups = filterGroups.value.filter(g =>
        g.rules.some(r => r.op === 'empty' || r.op === 'not_empty' || r.value.trim() !== ''),
    );
    if (activeGroups.length === 0) return true;
    const evalGroup = (g: FilterGroup) => g.match === 'and'
        ? g.rules.every(r => matchRule(item, r))
        : g.rules.some(r => matchRule(item, r));
    return groupCombinator.value === 'and'
        ? activeGroups.every(evalGroup)
        : activeGroups.some(evalGroup);
}

const sidebarWidth = ref(280);
function startSidebarResize(e: MouseEvent) {
    const startX = e.clientX;
    const startW = sidebarWidth.value;
    const onMove = (ev: MouseEvent) => {
        sidebarWidth.value = Math.min(460, Math.max(230, startW + (ev.clientX - startX)));
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

const libraryRoots = computed<string[]>(() =>
    Array.isArray($1t.settings.value.libraryRoots) ? $1t.settings.value.libraryRoots : [],
);
const libraryExcluded = computed<string[]>(() =>
    Array.isArray($1t.settings.value.libraryExcluded) ? $1t.settings.value.libraryExcluded : [],
);

function normPath(p: string): string {
    return p.trim().replace(/\\/g, '/').replace(/\/+$/, '');
}

function isUnderDir(filePath: string, dirPath: string): boolean {
    const fp = normPath(filePath);
    const dp = normPath(dirPath);
    if (!dp) return false;
    return fp === dp || fp.startsWith(dp + '/');
}

const rootStatsMap = computed<Record<string, { total: number; analyzed: number }>>(() => {
    const map: Record<string, { total: number; analyzed: number }> = {};
    for (const r of libraryRoots.value) {
        map[r] = { total: 0, analyzed: 0 };
    }
    for (const tr of state.tracks) {
        for (const r of libraryRoots.value) {
            if (isUnderDir(tr.path, r)) {
                map[r].total++;
                if (tr.analyzed) map[r].analyzed++;
            }
        }
    }
    return map;
});

const filteredTracks = computed<LibraryTrackItem[]>(() => {
    const q = state.searchQuery.trim().toLowerCase();
    const rootF = selectedRootFilter.value;

    const list = state.tracks.filter(item => {
        if (rootF && !isUnderDir(item.path, rootF)) return false;
        if (state.onlyUnanalyzed && item.analyzed) return false;
        if (!matchGroups(item)) return false;
        if (q) {
            const hay = `${item.artist} ${item.title} ${item.genre} ${item.key || ''} ${item.filename}`.toLowerCase();
            if (!hay.includes(q)) return false;
        }
        return true;
    });

    const dirMul = sortDir.value === 'asc' ? 1 : -1;
    const sb = sortBy.value;
    return [...list].sort((a, b) => {
        if (sb === 'bpm') return ((a.bpm ?? -1) - (b.bpm ?? -1)) * dirMul;
        if (sb === 'energy') return ((a.energy ?? -1) - (b.energy ?? -1)) * dirMul;
        if (sb === 'duration') return ((a.durationSec ?? 0) - (b.durationSec ?? 0)) * dirMul;
        if (sb === 'status') return (Number(a.analyzed) - Number(b.analyzed)) * dirMul;
        if (sb === 'key') return (a.key || '').localeCompare(b.key || '') * dirMul;
        if (sb === 'genre') return (a.genre || '').localeCompare(b.genre || '') * dirMul;
        if (sb === 'path') return a.path.localeCompare(b.path) * dirMul;
        if (sb === 'title') return (a.title || a.filename).localeCompare(b.title || b.filename) * dirMul;
        return (a.artist || '').localeCompare(b.artist || '') * dirMul;
    });
});

function fmtDuration(sec?: number): string {
    if (!sec || sec <= 0) return '—';
    const s = Math.round(sec);
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

function artUrl(path: string): string {
    return `${httpUrl()}/thumb?path=${encodeURIComponent(path)}`;
}

function onArtError(ev: Event) {
    const img = ev.target as HTMLImageElement | null;
    if (img && img.src !== PLACEHOLDER_IMG) {
        img.src = PLACEHOLDER_IMG;
    }
}

function folderLabel(p: string): string {
    const parts = p.replace(/[/\\]+$/, '').split(/[/\\]/);
    return parts[parts.length - 1] || p;
}

const folderPickerOpen = ref(false);
const folderPickerMode = ref<'root' | 'exclude'>('root');
const pickedFolder = ref('');

function openFolderPicker(mode: 'root' | 'exclude') {
    folderPickerMode.value = mode;
    pickedFolder.value = '';
    folderPickerOpen.value = true;
}

function confirmFolderPick() {
    const p = pickedFolder.value.trim();
    if (!p) return;
    if (folderPickerMode.value === 'root') addLibraryRoot(p);
    else addLibraryExclusion(p);
    folderPickerOpen.value = false;
}

function onRemoveRoot(r: string) {
    if (selectedRootFilter.value === r) selectedRootFilter.value = null;
    removeLibraryRoot(r);
}

function clearLibSearch() {
    state.searchQuery = '';
}

function openFolderInTag(dir: string) {
    $1t.settings.value.path = dir;
    $1t.loadQuickTag();
    router.push('/tag');
}

function openFolderInExplorer(dir: string) {
    const paneId = explorerState.value.activePaneId || 'left';
    $1t.explorer.openInActiveTab(paneId, dir);
    router.push('/explorer');
}

function analyzeFolder(dir: string) {
    $1t.settings.value.analyzer.path = dir;
    router.push({ path: '/analyzer', query: { tab: 'run' } });
}

function togglePlay(path: string) {
    if ($1t.player.value.path === path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
    } else {
        $1t.player.value.loadTrack(path);
    }
}

function playTrackNow(path: string) {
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

function loadTrackWithAutoplayState(path: string) {
    if (playbackOpt($1t.settings.value, 'continuePlayback') && $1t.player.value.playing) playTrackNow(path);
    else $1t.player.value.loadTrack(path);
}

function openInTag(path: string) {
    const dir = path.replace(/[/\\][^/\\]+$/, '');
    if (dir) openFolderInTag(dir);
    else router.push('/tag');
}

const editTagsPath = ref<string | undefined>(undefined);
const similarDialog = ref(false);
const similarTrackPath = ref<string | null>(null);

function openTagEditor(path: string) {
    editTagsPath.value = path;
}

function openSimilarDialog(path: string) {
    similarTrackPath.value = path;
    similarDialog.value = true;
}

function onCtxManualTag(path: string) {
    const dir = path.replace(/[/\\][^/\\]+$/, '');
    if (dir) $1t.settings.value.path = dir;
    router.push('/autotagger');
}

function onCtxTool(route: string, key: 'renamer' | 'loudness' | 'converter' | 'analyzer', path: string, query?: Record<string, string>) {
    const dir = path.replace(/[/\\][^/\\]+$/, '');
    if (dir && ($1t.settings.value as any)[key]) {
        ($1t.settings.value as any)[key].path = dir;
    }
    router.push(query ? { path: route, query } : route);
}

function onLibraryKeyDown(ev: KeyboardEvent) {
    const active = document.activeElement as HTMLElement | null;
    const tag = active?.tagName?.toUpperCase() || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA' || active?.isContentEditable) return;
    if (document.querySelector('.q-dialog')) return;
    const list = filteredTracks.value;
    if (list.length === 0) return;

    const code = ev.code;
    const key = ev.key;
    const mod = ev.ctrlKey || ev.metaKey;
    const plain = !mod && !ev.altKey;
    const step = (ev.altKey || mod) ? 10 : 1;
    const baseIdx = focusedIndex.value >= 0
        ? focusedIndex.value
        : list.findIndex(t => t.path === $1t.player.value.path);
    const isJ = code === 'KeyJ' || key === 'j' || key === 'J' || key === '∆' || (ev as any).keyCode === 74;
    const isK = code === 'KeyK' || key === 'k' || key === 'K' || key === '˚' || (ev as any).keyCode === 75;
    if (key === 'ArrowDown' || code === 'ArrowDown' || isJ) {
        ev.preventDefault();
        ev.stopPropagation();
        const next = Math.min(list.length - 1, Math.max(0, baseIdx + step));
        focusedIndex.value = next;
        libScrollRef.value?.scrollTo(next, 'center-force');
        const tr = list[next];
        if (tr?.available) loadTrackWithAutoplayState(tr.path);
    } else if (key === 'ArrowUp' || code === 'ArrowUp' || isK) {
        ev.preventDefault();
        ev.stopPropagation();
        const prev = Math.max(0, (baseIdx < 0 ? 0 : baseIdx) - step);
        focusedIndex.value = prev;
        libScrollRef.value?.scrollTo(prev, 'center-force');
        const tr = list[prev];
        if (tr?.available) loadTrackWithAutoplayState(tr.path);
    } else if (key === 'ArrowLeft' || (code === 'KeyH' && plain)) {
        ev.preventDefault();
        ev.stopPropagation();
        $1t.player.value.seek(Math.max(0, ($1t.player.value.position || 0) - 10000));
    } else if (key === 'ArrowRight' || (code === 'KeyL' && plain)) {
        ev.preventDefault();
        ev.stopPropagation();
        const dur = $1t.player.value.duration || 0;
        $1t.player.value.seek(Math.min(dur > 0 ? dur : Infinity, ($1t.player.value.position || 0) + 30000));
    } else if (code === 'Space') {
        ev.preventDefault();
        ev.stopPropagation();
        const cur = list[focusedIndex.value];
        if ($1t.player.value.path) {
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
        } else if (cur?.available) {
            playTrackNow(cur.path);
        }
    }
}

function updateLibHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const top = header ? header.getBoundingClientRect().height : 50;
    const bot = footer ? footer.getBoundingClientRect().height : 90;
    libRootHeight.value = `${Math.max(240, Math.round(window.innerHeight - top - bot))}px`;
}

onMounted(() => {
    registerLibraryEvents();
    updateLibHeight();
    window.addEventListener('resize', updateLibHeight);
    window.addEventListener('keydown', onLibraryKeyDown, true);
    loadLibraryTracks();
    $1t.onPlayerTrackEnded = () => {
        if (!playbackOpt($1t.settings.value, 'autoPlayNext')) return false;
        const list = filteredTracks.value;
        if (list.length === 0) return false;
        const curIdx = list.findIndex(tr => tr.path === $1t.player.value.path);
        const start = curIdx >= 0 ? curIdx + 1 : 0;
        for (let i = start; i < list.length; i++) {
            const next = list[i];
            if (next.available) {
                focusedIndex.value = i;
                libScrollRef.value?.scrollTo(i, 'center-force');
                playTrackNow(next.path);
                return true;
            }
        }
        return false;
    };
});

onUnmounted(() => {
    $1t.onPlayerTrackEnded = null;
    window.removeEventListener('resize', updateLibHeight);
    window.removeEventListener('keydown', onLibraryKeyDown, true);
});
</script>

<style scoped>
.lib-page {
    overflow: hidden;
    min-height: 0;
}
.lib-sidebar {
    flex-shrink: 0;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
    min-height: 0;
}
.lib-resizer {
    position: absolute;
    top: 0;
    right: -3px;
    width: 6px;
    height: 100%;
    cursor: col-resize;
    z-index: 10;
}
.lib-main {
    min-width: 0;
    min-height: 0;
}
.lib-toolbar {
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.lib-folder-item {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.05);
}
.lib-folder-item:hover {
    background: rgba(255, 255, 255, 0.06);
}
.lib-folder-active {
    background: rgba(0, 210, 191, 0.12);
    border-color: rgba(0, 210, 191, 0.45);
}
.lib-table {
    min-height: 0;
}
.lib-table :deep(table) {
    table-layout: fixed;
}
.lib-table :deep(thead tr th) {
    position: sticky;
    top: 0;
    z-index: 1;
    background: #141518;
}
.lib-th-sortable {
    cursor: pointer;
    user-select: none;
}
.lib-th-sortable:hover {
    color: #ffffff;
}
.lib-th-resizable {
    position: relative;
    user-select: none;
}
.lib-col-resizer {
    position: absolute;
    right: 0;
    top: 4px;
    bottom: 4px;
    width: 6px;
    cursor: col-resize;
    border-right: 1px solid rgba(255, 255, 255, 0.14);
}
.lib-col-resizer:hover {
    border-right-color: var(--q-primary);
}
.lib-track-row {
    user-select: none;
}
.lib-track-row:hover {
    background: rgba(255, 255, 255, 0.05);
}
.track-playing {
    background: rgba(0, 210, 191, 0.04);
}
.track-focused {
    background: rgba(0, 210, 191, 0.16) !important;
    box-shadow: inset 0 0 0 1px rgba(0, 210, 191, 0.45);
}
.track-missing {
    opacity: 0.65;
}
.lib-art {
    width: 28px;
    height: 28px;
    border-radius: 3px;
    object-fit: cover;
    flex-shrink: 0;
    background: rgba(255, 255, 255, 0.06);
}
</style>
