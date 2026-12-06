<template>
    <div class='tool-exp-wrap text-left'>
        <!-- Selected Path / M3U Bar -->
        <q-input
            dense
            filled
            :model-value='modelValue || ""'
            :label='label || (images ? t("tools.selectImage") : foldersOnly ? t("tools.selectFolder") : t("tools.inputPathOrM3u"))'
            :disable='disable'
            @update:model-value='(v) => emit("update:modelValue", String(v ?? ""))'
        >
            <template #prepend>
                <q-icon
                    :name='images ? "mdi-image-outline" : isM3uSelected ? "mdi-playlist-music" : "mdi-folder"'
                    :color='modelValue ? (isM3uSelected ? "amber-5" : "primary") : "grey-5"'
                    size='18px'
                />
            </template>
            <template #append>
                <q-chip
                    v-if='modelValue'
                    dense
                    square
                    size='sm'
                    :color='isM3uSelected ? "amber-9" : "grey-9"'
                    :text-color='isM3uSelected ? "white" : "primary"'
                    class='q-mr-xs text-weight-bold'
                >
                    {{ images ? t('tools.selectedImage') : isM3uSelected ? t('tools.selectedPlaylist') : t('tools.selectedFolder') }}
                </q-chip>
                <q-btn
                    v-if='modelValue && !disable'
                    flat
                    dense
                    round
                    size='xs'
                    icon='mdi-close'
                    color='grey-5'
                    @click='emit("update:modelValue", "")'
                />
            </template>
        </q-input>

        <!-- Embedded WaxLab Explorer (Folders & M3U only) -->
        <div
            class='tool-exp-card row no-wrap q-mt-sm'
            :class='{ "tool-exp-disabled": disable }'
        >
            <!-- Left Quick Access Sidebar -->
            <div class='tool-exp-side column no-wrap q-pa-xs'>
                <div class='col scroll q-gutter-y-sm'>
                    <!-- WaxLab DJ -->
                    <div v-if='streamDownloadDir || editsExportDir'>
                        <div class='tool-exp-sec text-grey-6'>{{ t('explorer.oneTagger') }}</div>
                        <div
                            v-if='streamDownloadDir'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(streamDownloadDir)'
                        >
                            <q-icon name='mdi-folder-download' size='14px' color='primary' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
                            <q-tooltip>{{ streamDownloadDir }}</q-tooltip>
                        </div>
                        <div
                            v-if='editsExportDir'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(editsExportDir)'
                        >
                            <q-icon name='mdi-content-cut' size='14px' color='primary' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
                            <q-tooltip>{{ editsExportDir }}</q-tooltip>
                        </div>
                    </div>

                    <!-- Quick Access -->
                    <div>
                        <div class='tool-exp-sec text-grey-6'>{{ t('explorer.quickAccess') }}</div>
                        <div
                            v-if='systemDirs.music'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(systemDirs.music)'
                        >
                            <q-icon name='mdi-folder-music' size='14px' color='primary' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
                        </div>
                        <div
                            v-if='systemDirs.downloads'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(systemDirs.downloads)'
                        >
                            <q-icon name='mdi-download' size='14px' color='primary' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
                        </div>
                        <div
                            v-if='systemDirs.documents'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(systemDirs.documents)'
                        >
                            <q-icon name='mdi-file-document-outline' size='14px' color='primary' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
                        </div>
                        <div
                            v-if='systemDirs.desktop'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(systemDirs.desktop)'
                        >
                            <q-icon name='mdi-monitor' size='14px' color='primary' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
                        </div>
                    </div>

                    <!-- External Storage -->
                    <div>
                        <div class='row items-center justify-between q-px-xs'>
                            <span class='tool-exp-sec text-grey-6 q-px-none'>{{ t('explorer.externalStorage') }}</span>
                            <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-6' @click='$1t.send("externalStorages")' />
                        </div>
                        <div v-if='explorerState.externalStorages.length === 0' class='text-caption text-grey-7 q-px-xs' style='font-size: var(--fs-xs);'>
                            {{ t('explorer.externalEmpty') }}
                        </div>
                        <div
                            v-for='drv in explorerState.externalStorages'
                            :key='drv.path'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(drv.path)'
                        >
                            <q-icon name='mdi-harddisk' size='14px' :color='drv.readOnly ? "amber-5" : "primary"' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ drv.name }}</span>
                            <q-tooltip>{{ drv.path }}</q-tooltip>
                        </div>
                    </div>

                    <!-- Favorites -->
                    <div v-if='favorites.length > 0'>
                        <div class='tool-exp-sec text-grey-6'>{{ t('explorer.favorites') }}</div>
                        <div
                            v-for='fav in favorites'
                            :key='fav'
                            class='tool-exp-place row items-center no-wrap clickable'
                            @click='openDir(fav)'
                        >
                            <q-icon name='mdi-star' size='14px' color='amber' class='q-mr-xs' />
                            <span class='col text-caption text-grey-3 ellipsis'>{{ baseName(fav) }}</span>
                            <q-tooltip>{{ fav }}</q-tooltip>
                        </div>
                    </div>
                </div>
            </div>

            <!-- Right Folder & M3U Browser -->
            <div class='col column no-wrap' style='min-width: 0;'>
                <!-- Nav + Breadcrumbs + Use this folder -->
                <div class='tool-exp-nav row items-center no-wrap q-px-xs q-py-xs' style='gap: var(--space-1);'>
                    <q-btn
                        flat dense round size='xs'
                        icon='mdi-arrow-left' color='grey-4'
                        :disable='pickerTab.historyIndex <= 0'
                        @click='$1t.explorer.pickerGoBack()'
                    >
                        <q-tooltip>{{ t('exp.back') }}</q-tooltip>
                    </q-btn>
                    <q-btn
                        flat dense round size='xs'
                        icon='mdi-arrow-up' color='grey-4'
                        :disable='!pickerTab.path || pickerTab.path === "/"'
                        @click='$1t.explorer.pickerGoUp()'
                    >
                        <q-tooltip>{{ t('exp.up') }}</q-tooltip>
                    </q-btn>
                    <q-btn
                        flat dense round size='xs'
                        icon='mdi-refresh' color='grey-4'
                        :loading='pickerTab.loading'
                        @click='$1t.explorer.pickerRefresh()'
                    >
                        <q-tooltip>{{ t('exp.refresh') }}</q-tooltip>
                    </q-btn>

                    <div class='col row items-center no-wrap tool-exp-breadcrumbs q-px-xs'>
                        <template v-for='(crumb, idx) in breadcrumbs' :key='crumb.path'>
                            <q-icon v-if='idx > 0' name='mdi-chevron-right' size='12px' color='grey-6' />
                            <span
                                class='tool-exp-crumb text-caption clickable q-px-xs rounded-borders'
                                :class='idx === breadcrumbs.length - 1 ? "text-primary text-weight-bold" : "text-grey-4"'
                                @click='openDir(crumb.path)'
                            >{{ crumb.label }}</span>
                        </template>
                    </div>

                    <q-btn
                        v-if='!images'
                        dense
                        unelevated
                        no-caps
                        size='xs'
                        color='primary'
                        text-color='black'
                        icon='mdi-check'
                        class='q-px-sm text-weight-bold q-ml-xs'
                        style='flex-shrink: 0;'
                        :disable='!pickerTab.path'
                        :label='t("tools.useCurrentFolder")'
                        @click='pickerTab.path && selectPath(pickerTab.path)'
                    />
                </div>

                <!-- Filter bar -->
                <div class='tool-exp-filter q-px-xs q-py-xs'>
                    <q-input
                        v-model='filter'
                        dense
                        filled
                        clearable
                        :placeholder='t("exp.filterPlaceholder")'
                        class='tool-exp-filter-input'
                    >
                        <template #prepend><q-icon name='mdi-magnify' size='14px' color='grey-5' /></template>
                    </q-input>
                </div>

                <!-- Virtualized Folder + M3U List -->
                <div class='col relative-position overflow-hidden'>
                    <div v-if='pickerTab.loading && visibleEntries.length === 0' class='row flex-center full-height'>
                        <q-spinner color='primary' size='24px' />
                    </div>
                    <div v-else-if='visibleEntries.length === 0' class='row flex-center full-height text-caption text-grey-6 q-px-md text-center'>
                        {{ images ? t('tools.emptyImages') : foldersOnly ? t('tools.emptyFolders') : t('tools.emptyFoldersOrM3u') }}
                    </div>
                    <q-virtual-scroll
                        v-else
                        class='full-height tool-exp-scroll'
                        :items='visibleEntries'
                        :virtual-scroll-item-size='32'
                        v-slot='{ item }'
                    >
                        <div
                            :key='item.path'
                            class='tool-exp-row row items-center no-wrap q-px-sm clickable'
                            :class='{ "tool-exp-row-selected": isPathSelected(item.path) }'
                            @click='images && item.dir ? openDir(item.path) : selectPath(item.path)'
                            @dblclick='item.dir ? openDir(item.path) : (selectPath(item.path), emit("confirm", item.path))'
                        >
                            <q-icon
                                :name='item.dir ? "mdi-folder" : images ? "mdi-image" : "mdi-playlist-music"'
                                :color='item.dir ? "primary" : images ? "teal-3" : "amber-5"'
                                size='16px'
                                class='q-mr-xs'
                                style='flex-shrink: 0;'
                            />
                            <span
                                class='col text-caption ellipsis'
                                :class='item.dir ? "text-grey-2 text-weight-medium" : images ? "text-grey-3" : "text-amber-3"'
                                style='min-width: 0;'
                            >
                                {{ item.filename }}
                            </span>
                            <q-badge
                                v-if='!item.dir && !images'
                                dense
                                color='amber-9'
                                text-color='white'
                                class='q-mr-xs'
                                style='font-size: var(--fs-2xs);'
                            >
                                M3U
                            </q-badge>
                            <q-icon
                                v-if='isPathSelected(item.path)'
                                name='mdi-check-circle'
                                color='primary'
                                size='15px'
                                class='q-mr-xs'
                                style='flex-shrink: 0;'
                            />
                            <q-btn
                                v-if='item.dir'
                                flat
                                dense
                                round
                                size='xs'
                                icon='mdi-chevron-right'
                                color='grey-5'
                                style='flex-shrink: 0;'
                                @click.stop='openDir(item.path)'
                            >
                                <q-tooltip>{{ t('tools.openFolder') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </q-virtual-scroll>
                </div>
            </div>
        </div>
    </div>
</template>

<script lang='ts' setup>
import { computed, onMounted, ref } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { explorerState, type ExplorerEntry } from '../scripts/explorer';

const props = defineProps<{
    modelValue?: string;
    disable?: boolean;
    label?: string;
    foldersOnly?: boolean;
    /** List folders and image files (cover art picker) instead of folders and playlists. */
    images?: boolean;
}>();

const emit = defineEmits<{
    (e: 'update:modelValue', value: string): void;
    /** Double-click on a file: pick it and confirm */
    (e: 'confirm', value: string): void;
}>();

const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp', 'gif', 'bmp', 'tif', 'tiff', 'heic'];

const $1t = get1t();
const { t } = useI18n();
const filter = ref('');

const pickerTab = computed(() => explorerState.value.picker);
const systemDirs = computed(() => $1t.info.value.systemDirs || {});
const streamDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || systemDirs.value.defaultStreamDir || systemDirs.value.downloads || '');
const editsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || systemDirs.value.defaultEditsDir || '');
const favorites = computed<string[]>(() =>
    Array.isArray($1t.settings.value.quickTag.favoriteFolders) ? $1t.settings.value.quickTag.favoriteFolders : []
);

function isM3uPath(p?: string): boolean {
    if (!p) return false;
    const low = p.trim().toLowerCase();
    return low.endsWith('.m3u') || low.endsWith('.m3u8');
}

const isM3uSelected = computed(() => !props.foldersOnly && !props.images && isM3uPath(props.modelValue));

function normalizePath(p?: string): string {
    return (p || '').replace(/[/\\]+$/, '');
}

function baseName(p: string): string {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}

function parentOf(p: string): string | undefined {
    const clean = normalizePath(p);
    const idx = Math.max(clean.lastIndexOf('/'), clean.lastIndexOf('\\'));
    if (idx <= 0) return idx === 0 ? '/' : undefined;
    const parent = clean.slice(0, idx);
    return /^[A-Za-z]:$/.test(parent) ? `${parent}\\` : parent;
}

function isPathSelected(p: string): boolean {
    const a = normalizePath(props.modelValue);
    const b = normalizePath(p);
    return !!a && !!b && a === b;
}

const breadcrumbs = computed(() => {
    const cur = pickerTab.value.path;
    if (!cur) return [];
    const winDrive = cur.match(/^([A-Za-z]:)(?:\\|\/|$)/);
    if (winDrive) {
        const parts = cur.slice(winDrive[1].length).split(/[\\/]/).filter(Boolean);
        const list = [{ label: winDrive[1], path: `${winDrive[1]}\\` }];
        let acc = winDrive[1];
        for (const p of parts) {
            acc += `\\${p}`;
            list.push({ label: p, path: acc });
        }
        return list;
    }
    const parts = cur.split('/').filter(Boolean);
    const list = [{ label: '/', path: '/' }];
    let acc = '';
    for (const p of parts) {
        acc += `/${p}`;
        list.push({ label: p, path: acc });
    }
    return list;
});

function isPlaylistEntry(entry: ExplorerEntry): boolean {
    if (entry.dir) return false;
    const ext = (entry.ext || '').toLowerCase();
    return entry.playlist || ext === 'm3u' || ext === 'm3u8';
}

const visibleEntries = computed<ExplorerEntry[]>(() => {
    const q = filter.value.trim().toLowerCase();
    const list = pickerTab.value.entries.filter((entry) => {
        if (!entry.dir) {
            if (props.images) {
                if (!IMAGE_EXTENSIONS.includes((entry.ext || '').toLowerCase())) return false;
            } else if (props.foldersOnly || !isPlaylistEntry(entry)) {
                return false;
            }
        }
        if (q && !entry.filename.toLowerCase().includes(q)) return false;
        return true;
    });
    return [...list].sort((a, b) => {
        if (a.dir !== b.dir) return a.dir ? -1 : 1;
        return a.filename.localeCompare(b.filename, undefined, { sensitivity: 'base' });
    });
});

function openDir(path?: string) {
    if (!path) return;
    filter.value = '';
    $1t.explorer.navigatePicker(path);
}

function selectPath(path: string) {
    emit('update:modelValue', path);
}

onMounted(() => {
    if (explorerState.value.externalStorages.length === 0) {
        $1t.send('externalStorages');
    }
    const current = (props.modelValue || '').trim();
    if (current) {
        const startDir = isM3uPath(current) || props.images ? parentOf(current) : current;
        if (startDir && normalizePath(pickerTab.value.path) !== normalizePath(startDir)) {
            $1t.explorer.navigatePicker(startDir);
            return;
        }
    }
    if (!pickerTab.value.path) {
        $1t.explorer.navigatePicker(systemDirs.value.music || undefined);
    }
});
</script>

<style scoped>
.tool-exp-card {
    height: 270px;
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-md);
    overflow: hidden;
}
.tool-exp-disabled {
    opacity: 0.5;
    pointer-events: none;
}
.tool-exp-side {
    width: 175px;
    flex-shrink: 0;
    background: #121316;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
    overflow: hidden;
}
.tool-exp-sec {
    font-size: var(--fs-2xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 0 4px;
    margin-bottom: 2px;
}
.tool-exp-place {
    height: 25px;
    padding: 0 5px;
    border-radius: var(--radius-sm);
}
.tool-exp-place:hover {
    background: rgba(255, 255, 255, 0.06);
}
.tool-exp-nav {
    background: #121316;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    min-height: 32px;
}
/* A long path is cut on the left, so the current folder (the end) stays in view; a short one stays
   left-aligned: the last crumb's auto margin takes the free space, and only when there is none
   does flex-end push the start out of view. Never a sideways scroll (layout refactor, Phase 5) */
.tool-exp-breadcrumbs {
    min-width: 0;
    overflow: hidden;
    white-space: nowrap;
    justify-content: flex-end;
}
.tool-exp-crumb {
    white-space: nowrap;
    flex-shrink: 0;
}
.tool-exp-crumb:last-child {
    margin-right: auto;
}
.tool-exp-crumb:hover {
    background: rgba(255, 255, 255, 0.06);
}
.tool-exp-filter {
    border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}
.tool-exp-filter-input :deep(.q-field__control) {
    min-height: 28px;
    height: 28px;
    font-size: var(--fs-sm);
}
.tool-exp-scroll {
    overflow-x: hidden;
}
.tool-exp-row {
    height: 32px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.04);
}
.tool-exp-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.tool-exp-row-selected {
    background: rgba(0, 210, 191, 0.14);
}
</style>
