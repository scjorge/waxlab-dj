<!-- Library scan and folder load progress, with pause and cancel (Tag screen) -->
<template>
<div v-if='$1t.quickTag.value.loadJobs.length > 0 || libState.scanning' class='q-mx-md q-mb-xs qt-fixed-section wl-stack-xs'>
    <div
        v-if='libState.scanning'
        class='row items-center justify-between wl-gap-x-sm q-px-sm q-py-xs rounded-borders'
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
        class='row items-center justify-between wl-gap-x-sm q-px-sm q-py-xs rounded-borders'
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
        <div class='row items-center no-wrap wl-gap-x-xs q-pl-xs' v-if='!job.scanning'>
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
</template>

<script lang='ts' setup>
import { libraryState as libState, cancelLibraryScan } from '../../scripts/library';
import { useQuickTagView } from './context';

const {
    $1t, t, toggleQuickTagLoadPause, cancelQuickTagLoad,
} = useQuickTagView();
</script>
