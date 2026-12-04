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
                                <span class="text-caption text-grey-5 monospace" style="font-size: var(--fs-xs);">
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
                        </div>
                    </div>
                </div>

                <div class="row items-center q-gutter-xs">
                    <q-btn
                        v-if="selectedRootFilter"
                        outline dense no-caps size="sm" color="primary" icon="mdi-tag-multiple"
                        :label="t('library.openInTag')"
                        @click="openFolderInTag(selectedRootFilter)"
                    />
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-tag-multiple"
                        :label="t('library.openInTag')"
                        @click="$1t.loadLibraryTracksInQuickTag(); router.push('/tag')"
                    />
                    <q-btn
                        flat round dense icon="mdi-refresh" color="grey-4"
                        :loading="state.loading || state.dashboardLoading"
                        @click="loadLibraryDashboard()"
                    >
                        <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
                    </q-btn>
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
                        {{ state.scanProgress.stage === 'scanning' ? t('library.scanStep1') : t('library.scanStep2', { i: state.scanProgress.folderIndex, n: state.scanProgress.totalFolders }) }}
                    </span>
                    <span class="text-weight-medium text-grey-2 ellipsis">
                        {{ folderLabel(state.scanProgress.currentSubdir || state.scanProgress.folder) }}
                    </span>
                    <q-tooltip>{{ state.scanProgress.currentSubdir || state.scanProgress.folder }}</q-tooltip>
                </div>
                <div class="row items-center no-wrap q-gutter-xs" style="flex-shrink: 0;">
                    <span class="monospace text-primary">
                        <template v-if="state.scanProgress.stage === 'scanning'">
                            {{ t('scan.foldersTracksFull', { dirs: state.scanProgress.dirsScanned, total: state.scanProgress.total }) }}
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

        <div v-if="state.loading && state.tracks.length === 0" class="col row flex-center">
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

        <!-- Dashboard-focused Library Overview -->
        <div v-else class="col scroll q-pa-md">
            <div v-if="state.dashboardLoading && !state.dashboard" class="row items-center q-gutter-sm q-pa-md text-caption text-grey-5">
                <q-spinner-dots color="primary" size="20px" />
                <span>{{ t('library.dash.computing') }}</span>
            </div>
            <div v-else-if="!state.dashboard || state.dashboard.totalTracks === 0" class="column flex-center text-grey-5 q-pa-xl">
                <q-icon name="mdi-music-off" size="52px" class="q-mb-sm text-grey-7" />
                <div class="text-body1 text-center q-mb-sm">{{ t('library.emptyTracks') }}</div>
                <q-btn
                    outline color="primary" no-caps icon="mdi-sync"
                    :label="t('library.scan')"
                    @click="syncLibrarySettingsAndScan(true)"
                />
            </div>
            <div v-else class="lib-dashboard column" style="gap: var(--space-4);">
                <!-- Row 1: Acervo & Analisadas on the same line -->
                <div class="lib-dash-grid-2">
                    <div class="lib-dash-card">
                        <div class="lib-dash-label">{{ t('library.dash.collection') }}</div>
                        <div class="lib-dash-value monospace ellipsis">{{ state.dashboard.totalTracks }} <span class="lib-dash-unit">{{ t('common.tracks') }}</span></div>
                        <div class="lib-dash-sub monospace ellipsis">
                            {{ fmtHours(state.dashboard.totalDurationSec) }} · {{ fmtBytes(state.dashboard.totalSizeBytes) }}
                        </div>
                    </div>

                    <div class="lib-dash-card column justify-center">
                        <div class="row items-center justify-between no-wrap">
                            <span class="lib-dash-label">{{ t('library.dash.analyzed') }}</span>
                            <span class="text-caption text-primary text-bold monospace">{{ fmtPct(dashAnalyzedPct) }}</span>
                        </div>
                        <div class="lib-dash-value monospace ellipsis">
                            {{ state.dashboard.analyzedCount }} <span class="lib-dash-unit">/ {{ state.dashboard.totalTracks }}</span>
                        </div>
                        <div class="lib-dash-track q-mt-xs">
                            <div class="lib-dash-fill-teal" :style="{ width: Math.min(100, dashAnalyzedPct) + '%' }"></div>
                        </div>
                    </div>
                </div>

                <!-- Row 2: Pendências -->
                <div class="lib-dash-card">
                    <div class="lib-dash-label q-mb-xs">{{ t('library.dash.pending') }}</div>
                    <div class="row wrap" style="gap: var(--space-3);">
                        <button
                            v-for="p in pendingPills"
                            :key="p.filter"
                            type="button"
                            class="lib-dash-pill"
                            :class="p.cls"
                            @click="openPendingInTag(p.filter)"
                        >
                            {{ t(p.label) }} <b>{{ p.count }}</b>
                            <q-icon name="mdi-arrow-right" size="12px" class="lib-dash-pill-go" />
                            <q-tooltip>{{ t('library.dash.openFiltered') }}</q-tooltip>
                        </button>
                        <span v-if="state.dashboard.missingCount > 0" class="lib-dash-pill lib-dash-pill-danger lib-dash-pill-static">
                            {{ t('library.dash.missing') }} <b>{{ state.dashboard.missingCount }}</b>
                            <q-tooltip>{{ t('library.dash.missingTip') }}</q-tooltip>
                        </span>
                        <span
                            v-if="pendingPills.length === 0 && !state.dashboard.missingCount"
                            class="text-caption text-teal-4"
                        >
                            {{ t('library.dash.allFilled') }}
                        </span>
                    </div>
                </div>

                <!-- Row 3: Qualidade / Formatos (barras separadas) -->
                <div class="lib-dash-card">
                    <div class="row items-center justify-between no-wrap q-mb-sm">
                        <span class="lib-dash-label">{{ t('library.dash.formats') }}</span>
                        <span class="text-caption text-blue-3 text-bold monospace">{{ fmtPct(dashLosslessPct) }} Lossless</span>
                    </div>
                    <div v-if="state.dashboard.formats.length === 0" class="text-caption text-grey-6">{{ t('library.dash.noFormats') }}</div>
                    <div v-else class="column" style="gap: var(--space-3);">
                        <div v-for="f in state.dashboard.formats" :key="f.label" class="row items-center no-wrap q-gutter-x-sm lib-dash-bar-row">
                            <span class="text-caption text-grey-3 monospace ellipsis lib-dash-row-name">{{ f.label }}</span>
                            <div class="col lib-dash-track">
                                <div class="lib-dash-fill-blue" :style="{ width: Math.min(100, f.percent) + '%' }"></div>
                            </div>
                            <span class="text-caption text-grey-4 monospace lib-dash-row-val">{{ fmtPct(f.percent) }} · {{ f.count }}</span>
                        </div>
                    </div>
                </div>

                <!-- Row 4: Top Gêneros -->
                <div class="lib-dash-card">
                    <div class="lib-dash-label q-mb-sm">{{ t('library.dash.topGenres') }}</div>
                    <div v-if="state.dashboard.genres.length === 0" class="text-caption text-grey-6">{{ t('library.dash.noGenres') }}</div>
                    <div v-else class="column" style="gap: var(--space-3);">
                        <div v-for="g in state.dashboard.genres" :key="g.label" class="row items-center no-wrap q-gutter-x-sm lib-dash-bar-row">
                            <span class="text-caption text-grey-3 ellipsis lib-dash-row-name">{{ g.label }}</span>
                            <div class="col lib-dash-track">
                                <div class="lib-dash-fill-teal" :style="{ width: Math.min(100, g.percent) + '%' }"></div>
                            </div>
                            <span class="text-caption text-grey-4 monospace lib-dash-row-val">{{ fmtPct(g.percent) }} · {{ g.count }}</span>
                        </div>
                    </div>
                </div>

                <!-- Row 5: BPM & Tonalidades -->
                <div class="lib-dash-card">
                    <div class="lib-dash-label q-mb-sm">{{ t('library.dash.bpmKeys') }}</div>
                    <div class="column q-mb-sm" style="gap: var(--space-3);">
                        <div v-for="b in state.dashboard.bpmBuckets" :key="b.label" class="row items-center no-wrap q-gutter-x-sm lib-dash-bar-row">
                            <span class="text-caption text-grey-3 monospace ellipsis lib-dash-row-name">{{ b.label }}</span>
                            <div class="col lib-dash-track">
                                <div class="lib-dash-fill-amber" :style="{ width: Math.min(100, b.percent) + '%' }"></div>
                            </div>
                            <span class="text-caption text-grey-4 monospace lib-dash-row-val">{{ fmtPct(b.percent) }} · {{ b.count }}</span>
                        </div>
                    </div>
                    <div v-if="state.dashboard.topKeys.length > 0" class="row items-center wrap q-mt-xs" style="gap: var(--space-3);">
                        <span class="text-caption text-grey-5" style="font-size: var(--fs-xs);">{{ t('library.dash.topKeys') }}</span>
                        <span v-for="k in state.dashboard.topKeys" :key="k.label" class="lib-dash-pill monospace">
                            <span class="text-weight-bold" :style="keyColor(k.label)">{{ k.label }}</span>
                            <b class="text-grey-4">{{ k.count }}</b>
                        </span>
                    </div>
                </div>
            </div>
        </div>
    </div>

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
import { PLACEHOLDER_IMG, keyColor } from '../scripts/quicktag';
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
    loadLibraryDashboard,
    type LibraryQuickFilter,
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
const showDashboard = ref(localStorage.getItem('waxlab_lib_dashboard') === '1');
type DashFilter = {
    kind: 'genre' | 'bpm' | 'key' | 'missingGenre' | 'missingBpm' | 'missingKey' | 'missingFile';
    value?: string;
    label: string;
};
const dashFilter = ref<DashFilter | null>(null);

function toggleDashboard() {
    showDashboard.value = !showDashboard.value;
    try { localStorage.setItem('waxlab_lib_dashboard', showDashboard.value ? '1' : '0'); } catch (_) {}
    if (showDashboard.value) {
        loadLibraryDashboard();
    }
}

function toggleDashFilter(f: DashFilter) {
    if (dashFilter.value && dashFilter.value.kind === f.kind && dashFilter.value.value === f.value) {
        dashFilter.value = null;
    } else {
        dashFilter.value = f;
    }
}

const pendingPills = computed(() => {
    const d = state.dashboard;
    if (!d) return [];
    const pills: { filter: LibraryQuickFilter; label: string; count: number; cls?: string }[] = [
        { filter: 'notAnalyzed', label: 'library.dash.notAnalyzed', count: Math.max(0, d.totalTracks - d.analyzedCount) },
        { filter: 'noGenre', label: 'library.dash.noGenre', count: d.missingGenreCount },
        { filter: 'noBpm', label: 'library.dash.noBpm', count: d.missingBpmCount },
        { filter: 'noKey', label: 'library.dash.noKey', count: d.missingKeyCount },
        { filter: 'duplicates', label: 'library.dash.duplicates', count: d.duplicateHashCount, cls: 'lib-dash-pill-warn' },
    ];
    return pills.filter(p => p.count > 0);
});

function openPendingInTag(filter: LibraryQuickFilter) {
    $1t.loadLibraryTracksInQuickTag(filter);
    router.push('/tag');
}

const dashAnalyzedPct = computed(() => {
    const d = state.dashboard;
    if (!d || d.totalTracks === 0) return 0;
    return Math.round((d.analyzedCount / d.totalTracks) * 1000) / 10;
});
const dashLosslessPct = computed(() => {
    const d = state.dashboard;
    if (!d || d.totalTracks === 0) return 0;
    return Math.round((d.losslessCount / d.totalTracks) * 1000) / 10;
});
const dashMp3Pct = computed(() => {
    const d = state.dashboard;
    if (!d || d.totalTracks === 0) return 0;
    return Math.round((d.mp3Count / d.totalTracks) * 1000) / 10;
});
const dashOtherPct = computed(() => {
    const d = state.dashboard;
    if (!d || d.totalTracks === 0) return 0;
    return Math.max(0, Math.round((100 - dashLosslessPct.value - dashMp3Pct.value) * 10) / 10);
});

function fmtPct(val: number): string {
    if (!val || isNaN(val)) return '0%';
    const r = Math.round(val * 10) / 10;
    return Number.isInteger(r) ? `${r}%` : `${r.toFixed(1)}%`;
}

function fmtHours(sec: number): string {
    if (!sec || sec <= 0) return '0h';
    const totalMin = Math.round(sec / 60);
    const h = Math.floor(totalMin / 60);
    const m = totalMin % 60;
    return h > 0 ? `${h}h ${m}m` : `${m}m`;
}

function fmtBytes(bytes: number): string {
    if (!bytes || bytes <= 0) return '0 MB';
    const gb = bytes / (1024 * 1024 * 1024);
    if (gb >= 1) return `${gb.toFixed(1)} GB`;
    return `${Math.round(bytes / (1024 * 1024))} MB`;
}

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
    const q = (state.searchQuery || '').trim().toLowerCase();
    const rootF = selectedRootFilter.value;
    const df = dashFilter.value;

    const list = state.tracks.filter(item => {
        if (rootF && !isUnderDir(item.path, rootF)) return false;
        if (state.onlyUnanalyzed && item.analyzed) return false;
        if (df) {
            const genreStr = item.genre || '';
            if (df.kind === 'missingGenre' && genreStr.trim() !== '') return false;
            if (df.kind === 'missingBpm' && item.bpm != null && item.bpm > 0) return false;
            if (df.kind === 'missingKey' && item.key && item.key.trim() !== '') return false;
            if (df.kind === 'missingFile' && item.available) return false;
            if (df.kind === 'genre') {
                const target = (df.value || '').toLowerCase();
                const parts = genreStr.split(',').map(s => s.trim().toLowerCase());
                if (!parts.includes(target)) return false;
            }
            if (df.kind === 'key' && (item.key || '').trim() !== df.value) return false;
            if (df.kind === 'bpm') {
                const b = item.bpm;
                if (df.value === 'Sem BPM') {
                    if (b != null && b > 0) return false;
                } else {
                    if (b == null || b <= 0) return false;
                    if (df.value === '< 100' && b >= 100) return false;
                    if (df.value === '100–117' && (b < 100 || b >= 118)) return false;
                    if (df.value === '118–125' && (b < 118 || b >= 126)) return false;
                    if (df.value === '126–135' && (b < 126 || b > 135)) return false;
                    if (df.value === '> 135' && b <= 135) return false;
                }
            }
        }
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
        if (sb === 'year') return ((a.year ?? 0) - (b.year ?? 0)) * dirMul;
        if (sb === 'fileSize') return ((a.fileSize ?? 0) - (b.fileSize ?? 0)) * dirMul;
        if (sb === 'status') return (Number(a.analyzed) - Number(b.analyzed)) * dirMul;
        if (sb === 'key') return (a.key || '').localeCompare(b.key || '') * dirMul;
        if (sb === 'genre') return (a.genre || '').localeCompare(b.genre || '') * dirMul;
        if (sb === 'album') return (a.album || '').localeCompare(b.album || '') * dirMul;
        if (sb === 'mood') return (a.mood || '').localeCompare(b.mood || '') * dirMul;
        if (sb === 'comment') return (a.comments || '').localeCompare(b.comments || '') * dirMul;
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
    loadLibraryDashboard();
    // Folder counters and the header count come from the track list: load it if not loaded yet
    if (state.tracks.length === 0 && !state.loading) {
        loadLibraryTracks();
    }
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
    border-radius: var(--radius-sm);
    object-fit: cover;
    flex-shrink: 0;
    background: rgba(255, 255, 255, 0.06);
}
.lib-dashboard {
    max-width: 680px;
    width: 100%;
    background: rgba(18, 20, 26, 0.9);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-md);
    padding: 12px 14px;
}
.lib-dash-row-name {
    width: 128px;
    flex-shrink: 0;
    white-space: nowrap;
}
.lib-dash-row-val {
    min-width: 96px;
    flex-shrink: 0;
    text-align: right;
    white-space: nowrap;
}
.lib-dash-grid-4 {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-3);
}
.lib-dash-grid-2 {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
}
@media (max-width: 960px) {
    .lib-dash-grid-4 { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .lib-dash-grid-2 { grid-template-columns: 1fr; }
}
.lib-dash-card {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: var(--radius-md);
    padding: 8px 10px;
}
.lib-dash-label {
    font-size: var(--fs-xs);
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: #8f96a3;
}
.lib-dash-value {
    font-size: var(--fs-lg);
    font-weight: 700;
    color: #f3f5f8;
    line-height: 1.25;
    margin-top: 2px;
}
.lib-dash-unit {
    font-size: var(--fs-xs);
    font-weight: 500;
    color: #8f96a3;
}
.lib-dash-sub {
    font-size: var(--fs-xs);
    color: #8f96a3;
    margin-top: 2px;
}
.lib-dash-track {
    height: 6px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-pill);
    overflow: hidden;
}
.lib-dash-segbar {
    display: flex;
    height: 6px;
    border-radius: var(--radius-pill);
    overflow: hidden;
    background: rgba(255, 255, 255, 0.08);
}
.lib-dash-fill-teal {
    height: 100%;
    border-radius: var(--radius-pill);
    background: linear-gradient(90deg, #00d2bf, #00a896);
}
.lib-dash-fill-amber {
    height: 100%;
    border-radius: var(--radius-pill);
    background: linear-gradient(90deg, #ffb300, #ff8f00);
}
.lib-dash-fill-blue {
    height: 100%;
    border-radius: var(--radius-pill);
    background: linear-gradient(90deg, #42a5f5, #1e88e5);
}
.lib-dash-pill {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: 2px 7px;
    font-size: var(--fs-xs);
    line-height: 1.4;
    border-radius: var(--radius-sm);
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.04);
    color: #cfd5df;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease;
}
.lib-dash-pill:hover {
    background: rgba(255, 255, 255, 0.09);
    border-color: rgba(255, 255, 255, 0.22);
}
.lib-dash-pill-active {
    background: rgba(0, 210, 191, 0.2) !important;
    border-color: #00d2bf !important;
    color: #00d2bf !important;
}
.lib-dash-pill-danger {
    border-color: rgba(244, 67, 54, 0.35);
    color: #ff8a80;
}
.lib-dash-pill-warn {
    border-color: rgba(255, 179, 0, 0.35);
    color: #ffd54f;
}
button.lib-dash-pill {
    font-family: inherit;
    outline: none;
}
button.lib-dash-pill:focus-visible {
    border-color: #00d2bf;
}
.lib-dash-pill-go {
    opacity: 0.45;
    transition: opacity 0.12s ease, transform 0.12s ease;
}
.lib-dash-pill:hover .lib-dash-pill-go {
    opacity: 1;
    transform: translateX(1px);
}
.lib-dash-pill-static {
    cursor: default;
}
.lib-dash-pill-static:hover {
    background: rgba(255, 255, 255, 0.04);
    border-color: rgba(244, 67, 54, 0.35);
}
.lib-dash-bar-row {
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    transition: background 0.12s ease;
}
.lib-dash-bar-row:hover {
    background: rgba(255, 255, 255, 0.05);
}
.lib-dash-bar-active {
    background: rgba(0, 210, 191, 0.14) !important;
}
</style>
