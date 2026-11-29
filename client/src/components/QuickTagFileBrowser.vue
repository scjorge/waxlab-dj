<template>
<div class='q-px-md'>

    <!-- Path -->
    <div class='text-weight-bold clickable path-display q-my-md' v-if='!editPath'>
        <div class='row items-center no-wrap'>
            <span class='col ellipsis' style="direction:ltr;">
                <span @click='browse' class='text-primary monospace q-pr-xs'>{{path}}</span>
                <q-icon name='mdi-pencil' class='q-pb-xs' @click='editPath = true'></q-icon>
            </span>
            <q-btn
                v-if='path'
                flat
                round
                dense
                size='xs'
                :icon='isFavorite(path) ? "mdi-star" : "mdi-star-outline"'
                :color='isFavorite(path) ? "amber" : "grey-5"'
                @click.stop='toggleFavorite(path)'
            >
                <q-tooltip>{{isFavorite(path) ? t('explorer.removeFav') : t('explorer.addFav')}}</q-tooltip>
            </q-btn>
        </div>
    </div>
    <div class='q-my-sm' v-if='editPath'>
        <form @submit.prevent='loadFiles()'>
            <q-input outlined dense v-model='path' @blur='editPath = false'></q-input>
        </form>
    </div>

    <div class='q-mb-sm'>
        <q-checkbox
            dense
            size='xs'
            v-model='$1t.settings.value.quickTag.recursive'
            :label='t("at.adv.includeSubfolders")'
            class='text-caption text-grey-4'
            @update:model-value='() => { $1t.saveSettings(false); $1t.loadQuickTag(); }'
        ></q-checkbox>
    </div>

    <!-- Acesso rápido (Sistema), OneTagger, Armazenamento Externo & Favoritos -->
    <div class='q-mb-sm'>
        <!-- Quick Access -->
        <div class='q-mb-xs'>
            <div class='qt-sec-header row items-center justify-between text-caption text-grey-6 text-uppercase q-mb-xs clickable' @click='toggleSection("quickAccess")'>
                <span>{{ t('explorer.quickAccess') }}</span>
                <q-icon :name='sections.quickAccess ? "mdi-chevron-down" : "mdi-chevron-right"' size='15px' />
            </div>
            <div v-show='sections.quickAccess'>
                <div
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": systemDirs.music && isSelected(systemDirs.music), "text-grey-4": !(systemDirs.music && isSelected(systemDirs.music))}'
                    @click='systemDirs.music ? openFolder(systemDirs.music) : openMusicFolder()'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-folder-music'></q-icon>
                    <span class='text-caption ellipsis'>{{ t('explorer.music') }}</span>
                    <q-tooltip>{{systemDirs.music || t('explorer.musicTooltip')}}</q-tooltip>
                </div>
                <div
                    v-if='systemDirs.downloads'
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": isSelected(systemDirs.downloads), "text-grey-4": !isSelected(systemDirs.downloads)}'
                    @click='openFolder(systemDirs.downloads)'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-download'></q-icon>
                    <span class='text-caption ellipsis'>{{ t('explorer.downloads') }}</span>
                    <q-tooltip>{{systemDirs.downloads}}</q-tooltip>
                </div>
                <div
                    v-if='systemDirs.documents'
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": isSelected(systemDirs.documents), "text-grey-4": !isSelected(systemDirs.documents)}'
                    @click='openFolder(systemDirs.documents)'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-file-document-outline'></q-icon>
                    <span class='text-caption ellipsis'>{{ t('explorer.documents') }}</span>
                    <q-tooltip>{{systemDirs.documents}}</q-tooltip>
                </div>
                <div
                    v-if='systemDirs.desktop'
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": isSelected(systemDirs.desktop), "text-grey-4": !isSelected(systemDirs.desktop)}'
                    @click='openFolder(systemDirs.desktop)'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-monitor'></q-icon>
                    <span class='text-caption ellipsis'>{{ t('explorer.desktop') }}</span>
                    <q-tooltip>{{systemDirs.desktop}}</q-tooltip>
                </div>
            </div>
        </div>

        <!-- External Storage (USB / External Drives) -->
        <div class='q-mt-xs q-mb-xs'>
            <div class='qt-sec-header row items-center justify-between text-caption text-grey-6 text-uppercase q-mb-xs clickable' @click='toggleSection("external")'>
                <span>{{ t('explorer.externalStorage') }}</span>
                <div class='row items-center no-wrap' style='gap: 2px;'>
                    <q-btn flat round dense size='xs' icon='mdi-refresh' color='grey-6' @click.stop='refreshExternalStorages'>
                        <q-tooltip>{{ t('explorer.refreshStorages') }}</q-tooltip>
                    </q-btn>
                    <q-icon :name='sections.external ? "mdi-chevron-down" : "mdi-chevron-right"' size='15px' />
                </div>
            </div>
            <div v-show='sections.external'>
                <div v-if='externalStorages.length === 0' class='text-caption text-grey-7 q-mb-xs'>
                    {{ t('explorer.externalEmpty') }}
                </div>
                <div
                    v-for='st in externalStorages'
                    :key='st.path'
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": isSelected(st.path), "text-grey-4": !isSelected(st.path)}'
                    @click='openFolder(st.path)'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-usb-flash-drive'></q-icon>
                    <span class='text-caption ellipsis'>{{st.name}}</span>
                    <q-tooltip>{{st.path}}</q-tooltip>
                </div>
            </div>
        </div>

        <!-- OneTagger / WaxLab Downloads -->
        <div class='q-mt-xs q-mb-xs'>
            <div class='qt-sec-header row items-center justify-between text-caption text-grey-6 text-uppercase q-mb-xs clickable' @click='toggleSection("oneTagger")'>
                <span>{{ t('explorer.oneTagger') }}</span>
                <q-icon :name='sections.oneTagger ? "mdi-chevron-down" : "mdi-chevron-right"' size='15px' />
            </div>
            <div v-show='sections.oneTagger'>
                <div
                    v-if='oneTaggerDownloadDir'
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": isSelected(oneTaggerDownloadDir), "text-grey-4": !isSelected(oneTaggerDownloadDir)}'
                    @click='openFolder(oneTaggerDownloadDir)'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-folder-download'></q-icon>
                    <span class='text-caption ellipsis'>{{ t('explorer.downloadStream') }}</span>
                    <q-tooltip>{{oneTaggerDownloadDir}}</q-tooltip>
                </div>
                <div
                    class='clickable te-file row items-center no-wrap'
                    :class='{"text-primary text-weight-bold qt-folder-selected": isSavedSelected, "text-grey-4": !isSavedSelected}'
                    @click='openSavedTracks()'
                >
                    <q-icon size='xs' class='q-mr-sm text-primary' name='mdi-bookmark-music'></q-icon>
                    <span class='text-caption ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
                </div>
            </div>
        </div>

        <!-- Favorites -->
        <div class='q-mt-xs'>
            <div class='qt-sec-header row items-center justify-between text-caption text-grey-6 text-uppercase q-mb-xs clickable' @click='toggleSection("favorites")'>
                <span>{{ t('explorer.favorites') }}</span>
                <q-icon :name='sections.favorites ? "mdi-chevron-down" : "mdi-chevron-right"' size='15px' />
            </div>
            <div v-show='sections.favorites'>
                <div v-if='favorites.length == 0' class='text-caption text-grey-7 q-mb-xs'>
                    {{ t('explorer.favoritesEmpty') }}
                </div>
                <div
                    v-for='fav in favorites'
                    :key='fav'
                    class='clickable te-file row items-center no-wrap qt-fav-row'
                    :class='{"text-primary": isSelected(fav), "text-grey-4": !isSelected(fav)}'
                    @click='openFolder(fav)'
                >
                    <q-icon size='xs' class='q-mr-sm text-amber' name='mdi-star'></q-icon>
                    <span class='text-caption col ellipsis'>{{folderName(fav)}}<q-tooltip>{{fav}}</q-tooltip></span>
                    <q-btn
                        flat
                        round
                        dense
                        size='xs'
                        icon='mdi-close'
                        color='grey-6'
                        class='qt-fav-remove'
                        @click.stop='toggleFavorite(fav)'
                    ><q-tooltip>{{ t('explorer.removeFav') }}</q-tooltip></q-btn>
                </div>
            </div>
        </div>
        <q-separator class='q-my-sm' color='dark' />
    </div>


    <div class='q-mt-sm'>
        <div class='qt-sec-header row items-center justify-between text-caption text-grey-6 text-uppercase q-mb-xs clickable' @click='toggleSection("folders")'>
            <span>{{ t('explorer.folders') }}</span>
            <q-icon :name='sections.folders ? "mdi-chevron-down" : "mdi-chevron-right"' size='15px' />
        </div>
        <div v-show='sections.folders'>
        <!-- Filter -->        
        <q-input dense filled :label='t("common.filter")' class='q-mb-sm' @update:model-value='applyFilter' v-model='filter'></q-input>

        <!-- Parent -->
        <div class='q-mb-sm clickable te-file' @click='loadFiles("..")'>
            <q-icon size='xs' class='q-mb-xs text-grey-5' name='mdi-folder-upload'></q-icon>
            <span class='q-ml-sm text-caption text-grey-5'>{{ t('explorer.parentFolder') }}</span>
        </div>

        <!-- Files -->
        <div v-for='file in files' :key='file.filename'>
            <div 
                class='clickable te-file row items-center no-wrap' 
                @click='(file.dir || file.playlist) ? loadFiles(file.filename) : loadFiles(file.path)'
                :class='{"text-primary": isSelected(file.path), "text-grey-5": !isSelected(file.path)}'
            >
                <q-icon size='xs' class='q-mb-xs text-grey-5' v-if='!file.dir && !file.playlist' name='mdi-music'></q-icon>
                <q-icon size='xs' class='q-mb-xs text-grey-5' v-if='file.dir' name='mdi-folder'></q-icon>
                <q-icon size='xs' class='q-mb-xs text-grey-5' v-if='file.playlist' name='mdi-playlist-music'></q-icon>
                <span class='q-ml-sm text-caption col ellipsis'>{{file.filename}}</span>
                <q-btn
                    v-if='file.dir && file.path'
                    flat
                    round
                    dense
                    size='xs'
                    :icon='isFavorite(file.path) ? "mdi-star" : "mdi-star-outline"'
                    :color='isFavorite(file.path) ? "amber" : "grey-7"'
                    @click.stop='toggleFavorite(file.path)'
                ><q-tooltip>{{isFavorite(file.path) ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}}</q-tooltip></q-btn>
            </div>
        </div>

    </div>
    </div>

</div>
</template>

<script lang='ts' setup>
import { computed, onMounted, ref } from 'vue';
import { get1t } from '../scripts/onetagger.js';
import { useI18n } from '../scripts/i18n';

const $1t = get1t();
const { t } = useI18n();
const path = ref($1t.settings.value.path);
const files = ref<any[]>([]);
const originalFiles = ref<any[]>([]);
const filter = ref<string | undefined>(undefined);
const initial = ref(true);
const editPath = ref(false);
const externalStorages = ref<{ name: string; path: string }[]>([]);

const SECTIONS_KEY = 'waxlab_qt_explorer_sections_v1';
const defaultSections = { quickAccess: true, oneTagger: true, external: true, favorites: true, folders: true };
function loadSections() {
    try {
        const raw = localStorage.getItem(SECTIONS_KEY);
        if (raw) return { ...defaultSections, ...JSON.parse(raw) };
    } catch {}
    return { ...defaultSections };
}
const sections = ref<Record<string, boolean>>(loadSections());
function toggleSection(key: string) {
    sections.value[key] = !sections.value[key];
    try { localStorage.setItem(SECTIONS_KEY, JSON.stringify(sections.value)); } catch {}
}
function refreshExternalStorages() {
    $1t.send('externalStorages');
}

const systemDirs = computed(() => $1t.info.value.systemDirs || {});
const oneTaggerDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || systemDirs.value.downloads || '');
const favorites = computed(() => {
    if (!Array.isArray($1t.settings.value.quickTag.favoriteFolders)) {
        $1t.settings.value.quickTag.favoriteFolders = [];
    }
    return $1t.settings.value.quickTag.favoriteFolders;
});

function folderName(p: string) {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}

function isFavorite(p?: string) {
    if (!p) return false;
    return favorites.value.includes(p);
}

function toggleFavorite(p?: string) {
    if (!p) return;
    const list = favorites.value;
    const idx = list.indexOf(p);
    if (idx >= 0) {
        list.splice(idx, 1);
    } else {
        list.push(p);
    }
    $1t.saveSettings(false);
}

let pendingFolderNav = false;
let pendingFolderTimer: any = null;
function startFolderNavGuard(): boolean {
    if (pendingFolderNav) return false;
    pendingFolderNav = true;
    clearTimeout(pendingFolderTimer);
    pendingFolderTimer = setTimeout(() => { pendingFolderNav = false; }, 1200);
    return true;
}
function endFolderNavGuard() {
    pendingFolderNav = false;
    clearTimeout(pendingFolderTimer);
}

function openFolder(target: string) {
    if (!target) return;
    if (target === path.value && target === $1t.settings.value.path && $1t.quickTag.value.loadedPath === target) return;
    if (!startFolderNavGuard()) return;
    $1t.settings.value.path = target;
    $1t.saveSettings(false);
    initial.value = false;
    $1t.send('quickTagFolder', { path: target });
}

function openMusicFolder() {
    if (!startFolderNavGuard()) return;
    initial.value = false;
    $1t.send('quickTagFolder', {});
}

function loadFiles(f?: string) {
    if (!initial.value && !startFolderNavGuard()) return;
    $1t.send('quickTagFolder', {path: path.value, subdir: f});
}

function browse() {
    $1t.browse('qt', path.value);
}

function applyFilter() {
    if (!filter.value || filter.value.trim().length == 0) {
        files.value = originalFiles.value;
        return;
    }
    files.value = originalFiles.value.filter(f => f.filename.toLowerCase().includes(filter.value?.toLowerCase()));
}

const isSavedSelected = computed(() => $1t.quickTag.value.loadedPath === '__saved__');

function openSavedTracks() {
    if (isSavedSelected.value) return;
    $1t.loadSavedTracks();
}

function isSelected(targetPath: string) {
    if (isSavedSelected.value) return false;
    const a = (targetPath || '').replace(/[/\\]+$/, '');
    const b = ($1t.settings.value.path || '').replace(/[/\\]+$/, '');
    return !!a && a === b;
}

onMounted(() => {
    // fix path loading
    path.value = $1t.settings.value.path;
    // Register events
    $1t.onQuickTagBrowserEvent = (json) => {
        switch (json.action) {
            case 'quickTagFolder':
                endFolderNavGuard();
                // Load dir
                if (!initial.value) {
                    const sameLoaded = json.path === $1t.quickTag.value.loadedPath && $1t.quickTag.value.tracks.length > 0;
                    $1t.settings.value.path = json.path;
                    $1t.saveSettings(false);
                    if (!sameLoaded) {
                        $1t.loadQuickTag();
                    }
                }
                initial.value = false;

                files.value = json.files ?? [];
                originalFiles.value = json.files ?? [];
                path.value = json.path;
                break;
            case 'pathUpdate':
                initial.value = true;
                $1t.send('quickTagFolder', { path: $1t.settings.value.path, subdir: '..' });
                break;
            case 'externalStorages':
                externalStorages.value = json.storages ?? [];
                break;
        }
    }

    initial.value = true;
    loadFiles('..');
    refreshExternalStorages();
});

</script>

<style scoped>
.qt-sec-header:hover {
    color: #d1d5db !important;
}
.qt-folder-selected {
    background: rgba(255, 255, 255, 0.06);
    border-radius: 4px;
    padding: 2px 6px;
    margin: 0 -6px;
}
</style>