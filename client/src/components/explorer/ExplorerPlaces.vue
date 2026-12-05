<template>
    <div class='col overflow-auto q-pa-sm' style='min-height: 0;'>
        <div class='q-gutter-y-md'>
        <!-- WaxLab DJ -->
        <div>
            <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.oneTagger') }}</div>
            <div class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='openLibraryFromTab'>
                <q-icon name='mdi-bookshelf' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('nav.library') }}</span>
            </div>
            <div class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='openSavedTracksFromTab'>
                <q-icon name='mdi-bookmark-music' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.savedTracks') }} ({{ $1t.settings.value.savedTracks.length }})</span>
            </div>
            <div v-if='oneTaggerDownloadDir' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, oneTaggerDownloadDir)'>
                <q-icon name='mdi-folder-download' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.downloadStream') }}</span>
            </div>
            <div v-if='editsExportDir' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, editsExportDir)'>
                <q-icon name='mdi-content-cut' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.edits') }}</span>
            </div>
        </div>

        <!-- Quick Access -->
        <div>
            <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.quickAccess') }}</div>
            <div class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.music || undefined)'>
                <q-icon name='mdi-folder-music' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.music') }}</span>
            </div>
            <div v-if='systemDirs.downloads' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.downloads)'>
                <q-icon name='mdi-download' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.downloads') }}</span>
            </div>
            <div v-if='systemDirs.documents' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.documents)'>
                <q-icon name='mdi-file-document-outline' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.documents') }}</span>
            </div>
            <div v-if='systemDirs.desktop' class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders' @click='$1t.explorer.openInActiveTab(paneId, systemDirs.desktop)'>
                <q-icon name='mdi-monitor' size='16px' color='primary' class='q-mr-sm' />
                <span class='text-caption text-grey-3 ellipsis'>{{ t('explorer.desktop') }}</span>
            </div>
        </div>

        <!-- External Storage -->
        <div>
            <div class='row items-center q-gutter-x-xs q-mb-xs'>
                <span class='text-caption text-grey-6 text-uppercase'>{{ t('explorer.externalStorage') }}</span>
                <q-btn flat dense round size='xs' icon='mdi-refresh' color='grey-5' @click='$1t.send("externalStorages")' />
            </div>
            <div v-if='explorerState.externalStorages.length === 0' class='text-caption text-grey-7 q-px-xs'>
                {{ t('explorer.externalEmpty') }}
            </div>
            <div v-else class='exp-home-drives-grid'>
                <div
                    v-for='drv in explorerState.externalStorages'
                    :key='drv.path'
                    class='exp-home-drive clickable q-pa-sm rounded-borders'
                    @click='$1t.explorer.openInActiveTab(paneId, drv.path)'
                >
                    <div class='row items-center no-wrap justify-between'>
                        <div class='row items-center no-wrap ellipsis'>
                            <q-icon name='mdi-harddisk' size='16px' color='primary' class='q-mr-xs' />
                            <span class='text-caption text-grey-2 text-weight-bold ellipsis'>{{ drv.name }}</span>
                        </div>
                        <q-badge v-if='drv.fsType' dense :color='drv.readOnly ? "amber-9" : "grey-8"' :text-color='drv.readOnly ? "white" : "grey-2"' style='font-size: var(--fs-2xs);'>
                            {{ drv.fsType }}{{ drv.readOnly ? ' · RO' : '' }}
                        </q-badge>
                    </div>
                    <div v-if='drv.totalBytes' class='q-mt-xs'>
                        <q-linear-progress :value='(drv.totalBytes - (drv.freeBytes || 0)) / drv.totalBytes' :color='drv.readOnly ? "amber-5" : "primary"' track-color='grey-9' size='5px' rounded />
                        <div class='text-grey-3 monospace q-mt-xs' style='font-size: var(--fs-sm);'>
                            <span class='text-weight-bold text-white'>{{ formatBytes(drv.freeBytes) }}</span> {{ t('exp.freeOf') }} {{ formatBytes(drv.totalBytes) }}
                        </div>
                    </div>
                </div>
            </div>
        </div>

        <!-- Favorites -->
        <div>
            <div class='text-caption text-grey-6 text-uppercase q-mb-xs'>{{ t('explorer.favorites') }}</div>
            <div v-if='favorites.length === 0' class='text-caption text-grey-7 q-px-xs'>{{ t('explorer.favoritesEmpty') }}</div>
            <div
                v-for='fav in favorites'
                :key='fav'
                class='clickable exp-home-item row items-center no-wrap q-px-xs q-py-xs rounded-borders'
                @click='$1t.explorer.openInActiveTab(paneId, fav)'
            >
                <q-icon name='mdi-star' size='15px' color='amber' class='q-mr-sm' />
                <span class='col text-caption text-grey-3 ellipsis'>{{ fav.split(/[/\\]/).filter(Boolean).pop() || fav }}</span>
            </div>
        </div>
        </div>
    </div>

</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { explorerState, formatBytes } from '../../scripts/explorer';
import { useFavorites } from './useFavorites';

const props = defineProps<{ paneId: 'left' | 'right'; compact?: boolean }>();

const $1t = get1t();
const router = useRouter();
const { t } = useI18n();
const { favorites } = useFavorites();

const systemDirs = computed(() => $1t.info.value.systemDirs || {});
const oneTaggerDownloadDir = computed(() => ($1t.settings.value.streamDownloadDir || '').trim() || systemDirs.value.defaultStreamDir || systemDirs.value.downloads || '');
const editsExportDir = computed(() => ($1t.settings.value.editsExportDir || '').trim() || systemDirs.value.defaultEditsDir || '');

function openLibraryFromTab() {
    $1t.loadLibraryTracksInQuickTag();
    if (!props.compact) router.push('/tag');
}

function openSavedTracksFromTab() {
    $1t.loadSavedTracks();
    if (!props.compact) router.push('/tag');
}
</script>

<style lang='scss' scoped>
.exp-home-drives-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 260px));
    gap: var(--space-3);
}
.exp-home-item {
    max-width: 280px;
}
.exp-home-item:hover, .exp-home-drive:hover {
    background: rgba(255, 255, 255, 0.06);
}
.exp-home-drive {
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(255, 255, 255, 0.05);
}
</style>
