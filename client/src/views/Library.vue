<template>
<div class="lib-page row no-wrap full-width" :style="{ '--lib-sidebar-w': sidebarWidth + 'px' }">
    <!-- The library folders and the ignored ones; the right edge drags to resize -->
    <div class="lib-sidebar relative-position">
        <LibraryFolderPanel :roots="libraryRoots" :excluded="libraryExcluded" :stats="rootStatsMap" @pick="openFolderPicker" />
        <div class="lib-resizer" data-test="lib-resizer" @mousedown.prevent="startSidebarResize"></div>
    </div>

    <!-- The overview, with the scan and Tag jobs' progress above it -->
    <div class="col column lib-main">
        <!-- Per-folder / per-stage Scan Progress Banner (Detailed) -->
        <div v-if="state.scanning" class="q-mx-sm q-mt-xs q-px-sm q-py-xs rounded-borders" style="background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.08);">
            <div class="row items-center justify-between text-caption wl-text-1 q-mb-xs no-wrap">
                <div class="row items-center no-wrap ellipsis" style="min-width: 0;">
                    <q-spinner-dots v-if="state.scanProgress.stage === 'scanning'" size="14px" color="primary" class="q-mr-xs" />
                    <q-icon v-else name="mdi-database-import-outline" size="14px" class="q-mr-xs text-primary" />
                    <span class="text-primary text-weight-bold q-mr-xs">
                        {{ state.scanProgress.stage === 'scanning' ? t('library.scanStep1') : t('library.scanStep2', { i: state.scanProgress.folderIndex, n: state.scanProgress.totalFolders }) }}
                    </span>
                    <span class="text-weight-medium wl-text-1 ellipsis">
                        {{ folderLabel(state.scanProgress.currentSubdir || state.scanProgress.folder) }}
                    </span>
                    <q-tooltip>{{ state.scanProgress.currentSubdir || state.scanProgress.folder }}</q-tooltip>
                </div>
                <div class="row items-center no-wrap wl-gap-xs" style="flex-shrink: 0;">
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
            class="q-mx-sm q-mt-xs q-px-sm q-py-xs rounded-borders row items-center justify-between text-caption wl-text-1"
            style="background: rgba(255, 193, 7, 0.08); border: 1px solid rgba(255, 193, 7, 0.3);"
        >
            <div class="row items-center no-wrap ellipsis" style="min-width: 0;">
                <q-spinner-dots size="14px" color="amber-4" class="q-mr-xs" />
                <span class="text-amber-4 text-weight-bold q-mr-xs">Tag:</span>
                <span class="ellipsis">{{ job.folderName }}</span>
                <span class="q-ml-xs wl-text-1 monospace" v-if="job.total > 0">({{ job.loaded }}/{{ job.total }})</span>
            </div>
        </div>

        <q-banner v-if="state.error" dense class="bg-red-10 text-white q-px-md q-py-xs">
            {{ state.error }}
        </q-banner>

        <div v-if="libraryRoots.length === 0" class="col column flex-center">
            <WlEmptyState icon="mdi-folder-music-outline" :title="t('library.title')" :text="t('library.emptyRoots')">
                <template #actions>
                    <q-btn
                        unelevated color="primary" text-color="black" no-caps icon="mdi-folder-plus-outline"
                        :label="t('library.addFolder')"
                        @click="openFolderPicker('root')"
                    />
                </template>
            </WlEmptyState>
        </div>
        <LibraryDashboard v-else class="col" :roots="libraryRoots.length" />
    </div>

    <!-- Folder picker (uses our own Explorer) -->
    <FolderPickerDialog v-model="folderPickerOpen" :title="folderPickerMode === 'root' ? t('library.addFolder') : t('library.addExcluded')" @pick="onFolderPicked" />
    <StandardizeDialog />
</div>
</template>

<script lang="ts" setup>
// The Collection: the library folders on the left, the overview of what they hold on the right
import { computed, onMounted, ref } from 'vue';
import LibraryDashboard from '../components/library/LibraryDashboard.vue';
import FolderPickerDialog from '../components/FolderPickerDialog.vue';
import LibraryFolderPanel from '../components/library/LibraryFolderPanel.vue';
import StandardizeDialog from '../components/standardize/StandardizeDialog.vue';
import { WlEmptyState } from '../components/ui';
import { isUnderDir } from '../logic/libraryView';
import { dragSidePanel } from '../scripts/dragWidth';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { addLibraryExclusion, addLibraryRoot, cancelLibraryScan, libraryState, loadLibraryDashboard, loadLibraryTracks, registerLibraryEvents } from '../scripts/library';

const $1t = get1t();
const { t } = useI18n();
const state = libraryState;

const SIDEBAR_KEY = 'waxlab_library_sidebar_w';
/** The width the user dragged the folder panel to (kept); a narrow window narrows it (Library.css) */
const sidebarWidth = ref(loadSidebarWidth());
function loadSidebarWidth(): number {
    try {
        const v = Number(localStorage.getItem(SIDEBAR_KEY));
        if (v >= 220 && v <= 520) return v;
    } catch { /* storage unavailable */ }
    return 300;
}
function startSidebarResize(e: MouseEvent) {
    dragSidePanel(e, {
        min: 220, max: 520,
        set: (w) => { sidebarWidth.value = w; },
        done: () => { try { localStorage.setItem(SIDEBAR_KEY, String(sidebarWidth.value)); } catch { /* storage unavailable */ } },
    });
}

const libraryRoots = computed<string[]>(() =>
    Array.isArray($1t.settings.value.libraryRoots) ? $1t.settings.value.libraryRoots : [],
);
const libraryExcluded = computed<string[]>(() =>
    Array.isArray($1t.settings.value.libraryExcluded) ? $1t.settings.value.libraryExcluded : [],
);

/** Tracks and analysed tracks under each root, for the folder list */
const rootStatsMap = computed<Record<string, { total: number; analyzed: number }>>(() => {
    const map: Record<string, { total: number; analyzed: number }> = {};
    for (const r of libraryRoots.value) map[r] = { total: 0, analyzed: 0 };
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

function folderLabel(p: string): string {
    const parts = p.replace(/[/\\]+$/, '').split(/[/\\]/);
    return parts[parts.length - 1] || p;
}

const folderPickerOpen = ref(false);
const folderPickerMode = ref<'root' | 'exclude'>('root');
function openFolderPicker(mode: 'root' | 'exclude') {
    folderPickerMode.value = mode;
    folderPickerOpen.value = true;
}
function onFolderPicked(p: string) {
    if (folderPickerMode.value === 'root') addLibraryRoot(p);
    else addLibraryExclusion(p);
}

onMounted(() => {
    registerLibraryEvents();
    loadLibraryDashboard();
    // The folder counters come from the track list: load it if not loaded yet
    if (state.tracks.length === 0 && !state.loading) loadLibraryTracks();
});
</script>

<style scoped src='./Library.css'></style>
