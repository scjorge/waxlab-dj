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
        <LibraryDashboard v-else class="col scroll q-pa-md" />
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
import LibraryDashboard from '../components/library/LibraryDashboard.vue';
import { compareLibraryTracks, isUnderDir, matchesSearch } from '../logic/libraryView';
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { QVirtualScroll } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { explorerState } from '../scripts/explorer';
import { addLibraryExclusion, addLibraryRoot, cancelLibraryScan, libraryState, LibraryTrackItem, loadLibraryTracks, registerLibraryEvents, removeLibraryExclusion, removeLibraryRoot, syncLibrarySettingsAndScan, loadLibraryDashboard } from '../scripts/library';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';
import { playbackOpt } from '../scripts/playbackOptions';

const $1t = get1t();
const router = useRouter();
const { t } = useI18n();

const state = libraryState;
const focusedIndex = ref(-1);
const libRootHeight = ref('calc(100vh - 150px)');
const libScrollRef = ref<InstanceType<typeof QVirtualScroll> | null>(null);
const selectedRootFilter = ref<string | null>(null);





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

// The list the keyboard moves through and autoplay follows (the selected folder, A–Z by artist).
// The Library shows the dashboard; the old track table is gone.
const filteredTracks = computed<LibraryTrackItem[]>(() => {
    const rootF = selectedRootFilter.value;
    const list = state.tracks.filter(item =>
        (!rootF || isUnderDir(item.path, rootF))
        && !(state.onlyUnanalyzed && item.analyzed)
        && matchesSearch(item, state.searchQuery || ''));
    return list.sort(compareLibraryTracks('artist', 'asc'));
});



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

<style scoped src='./Library.css'></style>
