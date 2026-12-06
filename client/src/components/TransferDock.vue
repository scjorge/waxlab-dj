<template>
    <div>
        <!-- Floating collapsed pill (shown after 400ms visual debounce or on pause/interrupted/error) -->
        <div
            v-if='showFloatingPill'
            class='transfer-pill clickable q-pa-sm'
            :class='{ "transfer-pill-alert": interruptedJobs.length > 0 || attentionJobs.length > 0 }'
            @click='transferState.drawerOpen = true'
        >
            <div class='row items-center no-wrap wl-gap-x-sm'>
                <q-circular-progress
                    v-if='activeJobs.length > 0'
                    :indeterminate='primaryActive?.status === "scanning" || primaryActive?.status === "queued"'
                    :value='Math.round(aggregateProgress * 100)'
                    size='26px'
                    :thickness='0.22'
                    color='primary'
                    track-color='grey-9'
                />
                <q-icon
                    v-else-if='interruptedJobs.length > 0 || attentionJobs.length > 0'
                    name='mdi-alert-circle'
                    color='amber-5'
                    size='24px'
                />
                <q-icon v-else name='mdi-pause-circle-outline' color='grey-4' size='24px' />

                <div class='col' style='min-width: 0;'>
                    <div class='row items-center no-wrap justify-between'>
                        <span class='text-caption text-weight-bold text-grey-2 ellipsis'>
                            <template v-if='activeJobs.length > 0'>
                                {{ t('transfer.activeCount', { count: activeJobs.length }) }}
                            </template>
                            <template v-else-if='interruptedJobs.length > 0'>
                                {{ t('transfer.status.interrupted') }} ({{ interruptedJobs.length }})
                            </template>
                            <template v-else>
                                {{ t('transfer.title') }} ({{ visibleDockJobs.length }})
                            </template>
                        </span>
                        <span v-if='activeJobs.length > 0' class='text-caption monospace text-primary q-ml-sm'>
                            {{ Math.round(aggregateProgress * 100) }}%
                        </span>
                    </div>
                    <div class='row items-center no-wrap justify-between text-grey-5 monospace' style='font-size: var(--fs-xs);'>
                        <span class='ellipsis'>
                            {{ primaryJob?.currentFile || primaryJob?.destLabel || primaryJob?.destDir || '' }}
                        </span>
                        <span v-if='activeJobs.length > 0' class='q-ml-sm' style='flex-shrink: 0;'>
                            {{ formatSpeed(totalSpeedBps) }} · {{ formatEta(primaryActive?.etaSec) }}
                        </span>
                    </div>
                    <q-linear-progress
                        v-if='activeJobs.length > 0'
                        :indeterminate='primaryActive?.status === "scanning" || primaryActive?.status === "queued"'
                        :value='aggregateProgress'
                        color='primary'
                        track-color='grey-9'
                        size='3px'
                        rounded
                        class='q-mt-xs'
                    />
                </div>
                <q-icon name='mdi-chevron-up' size='18px' color='grey-5' />
            </div>
        </div>

        <!-- Expanded Transfer Manager Panel -->
        <div v-if='transferState.drawerOpen' class='transfer-panel column no-wrap'>
            <!-- Header -->
            <div class='transfer-panel-header row items-center justify-between q-px-sm q-py-xs'>
                <div class='row items-center no-wrap wl-gap-x-xs'>
                    <q-icon name='mdi-swap-vertical' size='18px' color='primary' />
                    <span class='text-subtitle2 text-weight-bold text-grey-2'>{{ t('transfer.title') }}</span>
                    <q-badge v-if='activeJobs.length > 0' color='primary' text-color='black' class='text-weight-bold'>
                        {{ activeJobs.length }}
                    </q-badge>
                    <q-badge v-else-if='interruptedJobs.length > 0' color='amber-8' text-color='white'>
                        {{ interruptedJobs.length }}
                    </q-badge>
                </div>

                <div class='row items-center no-wrap wl-gap-x-xs'>
                    <q-btn
                        v-if='finishedJobs.length > 0'
                        flat
                        dense
                        no-caps
                        size='xs'
                        color='grey-4'
                        icon='mdi-broom'
                        :label='t("transfer.clearFinished")'
                        @click='$1t.transfers.clearFinished()'
                    />
                    <q-btn flat dense round size='xs' icon='mdi-tune' color='grey-4'>
                        <q-tooltip>{{ t('transfer.settings') }}</q-tooltip>
                        <q-menu anchor='top right' self='bottom right'>
                            <div class='q-pa-sm bg-dark text-white td-tip'>
                                <div class='text-caption text-weight-bold text-primary text-uppercase q-mb-xs'>
                                    {{ t('transfer.settings') }}
                                </div>
                                <div class='text-caption text-grey-5 q-mb-xs'>{{ t('transfer.conflictPolicy') }}</div>
                                <q-option-group
                                    v-model='transferState.preferences.conflictPolicy'
                                    :options='conflictOptions'
                                    color='primary'
                                    dense
                                    class='text-caption q-mb-sm'
                                    @update:model-value='persistPrefs'
                                />
                                <q-separator dark class='q-my-xs' />
                                <q-toggle
                                    v-model='transferState.preferences.verifyChecksum'
                                    :label='t("transfer.verifyChecksum")'
                                    color='primary'
                                    dense
                                    class='text-caption q-mt-xs'
                                    @update:model-value='persistPrefs'
                                />
                                <div class='text-grey-6 q-ml-lg q-mb-xs' style='font-size: var(--fs-xs);'>
                                    {{ t('transfer.verifyChecksumTip') }}
                                </div>
                                <q-toggle
                                    v-model='transferState.preferences.sanitizeFatNames'
                                    :label='t("transfer.sanitizeFat")'
                                    color='primary'
                                    dense
                                    class='text-caption q-mt-xs'
                                    @update:model-value='persistPrefs'
                                />
                                <div class='text-grey-6 q-ml-lg' style='font-size: var(--fs-xs);'>
                                    {{ t('transfer.sanitizeFatTip') }}
                                </div>
                            </div>
                        </q-menu>
                    </q-btn>
                    <q-btn flat dense round size='xs' icon='mdi-chevron-down' color='grey-4' @click='transferState.drawerOpen = false'>
                        <q-tooltip>{{ t('transfer.minimize') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>

            <div class='transfer-bg-note row items-center no-wrap q-px-sm q-py-xs text-grey-5' style='font-size: var(--fs-xs);'>
                <q-icon name='mdi-shield-check-outline' size='14px' color='primary' class='q-mr-xs' />
                <span class='ellipsis'>{{ t('transfer.backgroundNote') }}</span>
            </div>

            <!-- Power-Loss / Shutdown Recovery Banner -->
            <div v-if='interruptedJobs.length > 0' class='transfer-recovery-banner q-ma-sm q-pa-sm rounded-borders'>
                <div class='row items-start no-wrap'>
                    <q-icon name='mdi-power-plug-off' color='amber-5' size='18px' class='q-mr-xs q-mt-xs' />
                    <div class='col' style='min-width: 0;'>
                        <div class='text-caption text-weight-bold text-amber-4'>
                            {{ t('transfer.interruptedTitle') }}
                        </div>
                        <div class='text-grey-4 q-mt-xs' style='font-size: var(--fs-xs);'>
                            {{ t('transfer.interruptedMsg') }}
                        </div>
                    </div>
                </div>
            </div>

            <!-- Job list -->
            <div class='col overflow-auto q-pa-sm wl-stack-sm' style='min-height: 0;'>
                <div v-if='orderedJobs.length === 0' class='text-center text-caption text-grey-6 q-pa-lg'>
                    {{ t('transfer.empty') }}
                </div>

                <div
                    v-for='job in orderedJobs'
                    :key='job.jobId'
                    class='transfer-job-card q-pa-sm rounded-borders'
                    :class='{ "transfer-job-interrupted": job.status === "interrupted", "transfer-job-error": job.status === "failed" || job.status === "completedWithErrors" }'
                >
                    <!-- Card header -->
                    <div class='row items-center no-wrap justify-between q-mb-xs'>
                        <div class='row items-center no-wrap col' style='min-width: 0;'>
                            <q-icon :name='opIcon(job.op)' :color='statusColor(job.status)' size='16px' class='q-mr-xs' />
                            <span class='text-caption text-weight-bold text-grey-2 ellipsis'>
                                {{ opLabel(job.op) }} · {{ sourceSummary(job) }}
                            </span>
                        </div>
                        <q-badge :color='statusBadgeColor(job.status)' :text-color='statusBadgeText(job.status)' class='q-ml-xs text-weight-medium' style='font-size: var(--fs-2xs);'>
                            {{ statusLabel(job.status) }}
                        </q-badge>
                    </div>

                    <!-- Destination -->
                    <div v-if='job.destDir' class='row items-center no-wrap text-grey-5 q-mb-xs' style='font-size: var(--fs-xs);'>
                        <q-icon name='mdi-arrow-right-thin' size='14px' class='q-mr-xs' />
                        <span class='ellipsis col'>{{ job.destDir }}</span>
                        <q-badge v-if='job.destLabel' outline color='grey-6' class='q-ml-xs' style='font-size: var(--fs-2xs);'>
                            {{ job.destLabel }}
                        </q-badge>
                    </div>

                    <!-- Waiting volume warning -->
                    <div v-if='job.missingVolume' class='text-amber-4 q-mb-xs' style='font-size: var(--fs-xs);'>
                        <q-icon name='mdi-usb-flash-drive-outline' size='13px' class='q-mr-xs' />
                        {{ t('transfer.waitingVolume', { volume: job.missingVolume }) }}
                    </div>

                    <!-- Queued behind another job on same volume -->
                    <div v-else-if='job.status === "queued" && hasOtherRunningOnSameDest(job)' class='text-grey-4 q-mb-xs' style='font-size: var(--fs-xs);'>
                        <q-icon name='mdi-clock-outline' size='13px' class='q-mr-xs text-primary' />
                        {{ t('transfer.queuedWaiting', { volume: job.destLabel || job.destDir || "volume" }) }}
                    </div>

                    <!-- Progress bar -->
                    <q-linear-progress
                        :indeterminate='job.status === "scanning" || job.status === "queued"'
                        :value='jobProgress(job)'
                        :color='statusColor(job.status)'
                        track-color='grey-9'
                        size='6px'
                        rounded
                        class='q-mb-xs'
                    />

                    <!-- Stats row -->
                    <div class='row items-center justify-between text-grey-4 monospace' style='font-size: var(--fs-xs);'>
                        <span>
                            <template v-if='job.totalBytes > 0'>
                                {{ formatBytes(job.doneBytes) || '0 B' }} / {{ formatBytes(job.totalBytes) }} ({{ Math.round(jobProgress(job) * 100) }}%)
                            </template>
                            <template v-else>
                                {{ job.doneFiles }} / {{ job.totalFiles }} {{ t('transfer.files') }}
                            </template>
                        </span>
                        <span>
                            {{ job.doneFiles }}/{{ job.totalFiles }} {{ t('transfer.files') }}
                            <template v-if='isActiveStatus(job.status) && job.speedBps > 0'>
                                · {{ formatSpeed(job.speedBps) }} · {{ formatEta(job.etaSec) }}
                            </template>
                        </span>
                    </div>

                    <!-- Current file + large-file sub-progress -->
                    <div v-if='job.currentFile' class='q-mt-xs'>
                        <div class='text-grey-5 ellipsis' style='font-size: var(--fs-xs);'>
                            {{ job.currentFile }}
                            <q-tooltip>{{ job.currentFile }}</q-tooltip>
                        </div>
                        <q-linear-progress
                            v-if='job.currentFileTotalBytes >= 20 * 1024 * 1024'
                            :value='Math.min(1, job.currentFileBytes / Math.max(1, job.currentFileTotalBytes))'
                            color='grey-5'
                            track-color='grey-9'
                            size='2px'
                            class='q-mt-xs'
                        />
                    </div>

                    <!-- Error banner -->
                    <div v-if='job.errorMessage' class='text-red-4 q-mt-xs' style='font-size: var(--fs-xs); word-break: break-word;'>
                        {{ job.errorMessage }}
                    </div>

                    <!-- Expandable warnings / per-file errors -->
                    <q-expansion-item
                        v-if='job.recentErrors.length > 0 || job.warnings.length > 0'
                        dense
                        header-class='q-px-none text-caption text-amber-4'
                        :label='`${job.failedFiles} ${t("transfer.errors")}${job.warnings.length ? " · " + job.warnings.length + " " + t("transfer.warnings") : ""}`'
                        class='q-mt-xs'
                    >
                        <div class='q-pa-xs rounded-borders td-errors'>
                            <div v-for='(w, wi) in job.warnings' :key='"w" + wi' class='text-amber-3 q-mb-xs' style='font-size: var(--fs-xs);'>
                                {{ w }}
                            </div>
                            <div v-for='(err, ei) in job.recentErrors' :key='"e" + ei' class='text-red-3 q-mb-xs' style='font-size: var(--fs-xs); word-break: break-all;'>
                                <strong>{{ fileName(err.path) }}</strong>: {{ err.message }}
                            </div>
                        </div>
                    </q-expansion-item>

                    <!-- Card Actions -->
                    <div class='row items-center justify-end wl-gap-x-xs q-mt-xs'>
                        <q-btn
                            v-if='job.status === "queued"'
                            unelevated dense no-caps size='xs' color='primary' text-color='black' class='text-weight-bold' icon='mdi-flash' :label='t("transfer.startNow")'
                            @click='$1t.transfers.prioritize(job.jobId)'
                        />
                        <q-btn
                            v-if='isActiveStatus(job.status)'
                            flat dense no-caps size='xs' color='grey-3' icon='mdi-pause' :label='t("transfer.pause")'
                            @click='$1t.transfers.pause(job.jobId)'
                        />
                        <q-btn
                            v-if='job.canResume'
                            unelevated dense no-caps size='xs' color='primary' text-color='black' class='text-weight-bold' icon='mdi-play' :label='t("transfer.resume")'
                            @click='$1t.transfers.resume(job.jobId)'
                        />
                        <q-btn
                            v-if='job.failedFiles > 0 || job.status === "failed"'
                            flat dense no-caps size='xs' color='amber-4' icon='mdi-refresh' :label='t("transfer.retryFailed")'
                            @click='$1t.transfers.retryFailed(job.jobId)'
                        />
                        <q-btn
                            v-if='isActiveStatus(job.status) || job.canResume'
                            flat dense no-caps size='xs' color='red-4' icon='mdi-close' :label='t("transfer.cancel")'
                        >
                            <q-menu anchor='top right' self='bottom right'>
                                <q-list class='wl-menu-md' dense>
                                    <q-item clickable v-close-popup @click='$1t.transfers.cancel(job.jobId, false)'>
                                        <q-item-section avatar><q-icon name='mdi-stop-circle-outline' size='xs' color='grey-3' /></q-item-section>
                                        <q-item-section class='text-caption'>{{ t('transfer.cancelKeepCopied') }}</q-item-section>
                                    </q-item>
                                    <q-item v-if='job.op !== "delete" && job.op !== "deletePermanent"' clickable v-close-popup @click='$1t.transfers.cancel(job.jobId, true)'>
                                        <q-item-section avatar><q-icon name='mdi-delete-sweep-outline' size='xs' color='red-4' /></q-item-section>
                                        <q-item-section class='text-caption text-red-4'>{{ t('transfer.cancelDeletePartial') }}</q-item-section>
                                    </q-item>
                                </q-list>
                            </q-menu>
                        </q-btn>
                        <q-btn
                            v-if='job.destDir && job.op !== "delete" && job.op !== "deletePermanent"'
                            flat dense no-caps size='xs' color='grey-4' icon='mdi-folder-open-outline' :label='t("transfer.openDest")'
                            @click='openDestination(job.destDir)'
                        />
                        <q-btn
                            v-if='!isActiveStatus(job.status)'
                            flat dense no-caps size='xs' color='grey-5' icon='mdi-close' :label='t("transfer.dismiss")'
                            @click='$1t.transfers.dismiss(job.jobId)'
                        />
                    </div>
                </div>
            </div>
        </div>
    </div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { formatBytes } from '../scripts/explorer';
import { useI18n } from '../scripts/i18n';
import {
    activeJobs,
    aggregateProgress,
    attentionJobs,
    finishedJobs,
    formatEta,
    formatSpeed,
    interruptedJobs,
    isActiveStatus,
    saveTransferPreferences,
    showFloatingPill,
    totalSpeedBps,
    transferState,
    TransferJobSummary,
    TransferOp,
    JobStatus,
    visibleDockJobs,
} from '../scripts/transfers';

const $1t = get1t();
const router = useRouter();
const { t } = useI18n();

const conflictOptions = computed(() => [
    { label: t('transfer.conflictRename'), value: 'rename' },
    { label: t('transfer.conflictSkipIdentical'), value: 'skipIdentical' },
    { label: t('transfer.conflictOverwrite'), value: 'overwrite' },
]);

function persistPrefs() {
    saveTransferPreferences(transferState.value.preferences);
}

const primaryActive = computed(() => activeJobs.value[0] || null);
const primaryJob = computed(() => activeJobs.value[0] || interruptedJobs.value[0] || visibleDockJobs.value[0] || null);

const orderedJobs = computed(() => {
    const rank = (s: JobStatus): number => {
        if (s === 'interrupted') return 0;
        if (isActiveStatus(s)) return 1;
        if (s === 'paused') return 2;
        if (s === 'failed' || s === 'completedWithErrors') return 3;
        return 4;
    };
    return [...transferState.value.jobs].sort((a, b) => {
        const ra = rank(a.status);
        const rb = rank(b.status);
        if (ra !== rb) return ra - rb;
        return b.createdAt - a.createdAt;
    });
});

function jobProgress(job: TransferJobSummary): number {
    if (job.totalBytes > 0) {
        return Math.max(0, Math.min(1, job.doneBytes / job.totalBytes));
    }
    if (job.totalFiles > 0) {
        return Math.max(0, Math.min(1, job.doneFiles / job.totalFiles));
    }
    return job.status === 'completed' ? 1 : 0;
}

function fileName(p: string): string {
    return p.split(/[/\\]/).filter(Boolean).pop() || p;
}

function sourceSummary(job: TransferJobSummary): string {
    if (!job.sources.length) return '';
    const first = fileName(job.sources[0]);
    return job.sources.length === 1 ? first : `${first} (+${job.sources.length - 1})`;
}

function hasOtherRunningOnSameDest(job: TransferJobSummary): boolean {
    return activeJobs.value.some(
        (other) =>
            other.jobId !== job.jobId &&
            other.status !== 'queued' &&
            (other.destLabel && job.destLabel
                ? other.destLabel === job.destLabel
                : other.destDir === job.destDir)
    );
}

function opIcon(op: TransferOp): string {
    switch (op) {
        case 'copy': return 'mdi-content-copy';
        case 'move': return 'mdi-file-move-outline';
        case 'duplicate': return 'mdi-content-duplicate';
        case 'delete': return 'mdi-delete-outline';
        case 'deletePermanent': return 'mdi-delete-forever';
    }
}

function opLabel(op: TransferOp): string {
    return t(`transfer.op.${op}`);
}

function statusLabel(s: JobStatus): string {
    return t(`transfer.status.${s}`);
}

function statusColor(s: JobStatus): string {
    if (s === 'completed') return 'positive';
    if (s === 'interrupted' || s === 'completedWithErrors' || s === 'paused') return 'amber-5';
    if (s === 'failed' || s === 'cancelled') return 'red-4';
    return 'primary';
}

function statusBadgeColor(s: JobStatus): string {
    if (s === 'completed') return 'green-9';
    if (s === 'interrupted' || s === 'completedWithErrors') return 'amber-9';
    if (s === 'paused') return 'grey-8';
    if (s === 'failed' || s === 'cancelled') return 'red-9';
    return 'primary';
}

function statusBadgeText(s: JobStatus): string {
    if (isActiveStatus(s)) return 'black';
    return 'white';
}

function openDestination(destDir: string) {
    $1t.explorer.openInActiveTab($1t.explorerState.value.activePaneId, destDir);
    if (!router.currentRoute.value.path.startsWith('/explorer')) {
        router.push('/explorer');
    }
}
</script>

<style lang='scss' scoped>
/* The detail tooltip of a transfer: room for a path and its progress */
.td-tip { width: 280px; }
/* The list of failed files scrolls past a few lines */
.td-errors { background: rgba(0, 0, 0, 0.28); max-height: 120px; overflow-y: auto; }
.transfer-pill {
    position: fixed;
    right: 16px;
    bottom: 84px;
    z-index: 2500;
    width: 310px;
    max-width: calc(100vw - 32px);
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: var(--radius-md);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.55);
    transition: border-color 0.15s ease, transform 0.15s ease;
}
.transfer-pill:hover {
    border-color: var(--q-primary);
    transform: translateY(-1px);
}
.transfer-pill-alert {
    border-color: rgba(255, 193, 7, 0.65);
}

.transfer-panel {
    position: fixed;
    right: 16px;
    bottom: 84px;
    z-index: 2600;
    width: 450px;
    max-width: calc(100vw - 24px);
    max-height: 70vh;
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: var(--radius-md);
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.65);
    overflow: hidden;
}
.transfer-panel-header {
    background: #101114;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    flex-shrink: 0;
}
.transfer-bg-note {
    background: rgba(255, 255, 255, 0.025);
    border-bottom: 1px solid rgba(255, 255, 255, 0.05);
    flex-shrink: 0;
}
.transfer-recovery-banner {
    background: rgba(255, 193, 7, 0.1);
    border: 1px solid rgba(255, 193, 7, 0.35);
    flex-shrink: 0;
}
.transfer-job-card {
    background: #181a1f;
    border: 1px solid rgba(255, 255, 255, 0.06);
}
.transfer-job-interrupted {
    border-color: rgba(255, 193, 7, 0.55);
}
.transfer-job-error {
    border-color: rgba(244, 67, 54, 0.45);
}
</style>
