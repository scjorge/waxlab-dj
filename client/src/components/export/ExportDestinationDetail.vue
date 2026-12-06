<!-- One destination in full: Sync now / Stop / Edit / Delete; where it stands with what changed
     since the last sync (and a preview of what a sync would do); the last sync with its problems,
     Retry failed and its log; the history of its last syncs; what it exports. -->
<template>
<div class='edd column no-wrap' data-test='export-detail'>
    <div class='edd__head row no-wrap items-center wl-gap-sm q-pa-md'>
        <q-icon :name='KIND_ICON[d.kind]' size='28px' color='grey-2' />
        <div class='edd__title column'>
            <span class='text-subtitle1 text-weight-bold text-grey-1 ellipsis'>{{ d.name }}</span>
            <span class='text-caption text-grey-5 ellipsis'>{{ where }}</span>
        </div>
        <q-btn
            v-if='view.state === "running"'
            unelevated no-caps color='red-5' icon='mdi-stop' :label='t("export.stop")'
            data-test='export-stop' @click='stopSync'
        />
        <q-btn
            v-else
            unelevated no-caps color='primary' text-color='black' icon='mdi-sync' :label='t("export.syncNow")'
            :disable='!canSync(view)' data-test='export-sync' @click='syncDestination(d.id)'
        />
        <q-btn flat round dense icon='mdi-pencil-outline' color='grey-4' :disable='view.state === "running"' data-test='export-edit' @click='editDestination(view)'>
            <q-tooltip>{{ t('export.edit') }}</q-tooltip>
        </q-btn>
        <q-btn flat round dense icon='mdi-delete-outline' color='red-4' :disable='view.state === "running"' data-test='export-delete' @click='confirmDelete = true'>
            <q-tooltip>{{ t('export.delete') }}</q-tooltip>
        </q-btn>
    </div>

    <q-scroll-area class='col'>
        <div class='q-pa-md column wl-gap-y-md'>
            <WlSection :title='t("export.status")'>
                <div class='row no-wrap items-center wl-gap-sm' data-test='export-state'>
                    <q-icon :name='STATE_LOOK[view.state].icon' :color='STATE_LOOK[view.state].color' size='20px' />
                    <span class='text-body2' :class='`text-${STATE_LOOK[view.state].color}`'>{{ stateText }}</span>
                    <q-btn
                        v-if='view.runningJob' flat dense no-caps size='sm' color='primary' :label='t("jobs.openLog")'
                        @click='openSyncLog(view.runningJob)'
                    />
                </div>
                <div v-if='view.missingChoices.length' class='text-caption text-warning'>
                    {{ t('export.missingChoices', { n: view.missingChoices.length }) }}
                </div>
                <div v-if='view.changes.length' class='wl-stack-xs' data-test='export-changes'>
                    <div v-for='c in view.changes.slice(0, 12)' :key='c.key' class='row no-wrap items-center wl-gap-xs text-caption'>
                        <q-icon :name='CHANGE_ICON[c.kind]' :color='c.kind === "removed" ? "red-4" : "primary"' />
                        <span class='edd__grow text-grey-2 ellipsis'>{{ c.label }}</span>
                        <span class='text-grey-5 monospace'>{{ trackCounts(c.tracksBefore, c.tracksNow) }}</span>
                    </div>
                    <div v-if='view.changes.length > 12' class='text-caption text-grey-5'>
                        {{ t('export.moreChanges', { n: view.changes.length - 12 }) }}
                    </div>
                </div>
                <div>
                    <q-btn flat dense no-caps size='sm' color='grey-4' icon='mdi-eye-outline' :label='t("export.preview")' data-test='export-preview' @click='previewDestination(d.id)' />
                </div>
                <div v-if='preview' class='wl-stack-xs' data-test='export-preview-rows'>
                    <div v-if='preview.length === 0' class='text-caption text-grey-5'>{{ t('export.previewEmpty') }}</div>
                    <div v-for='(r, i) in preview' :key='i' class='row no-wrap items-center wl-gap-xs text-caption'>
                        <q-badge :color='PREVIEW_COLOR[r.action]' text-color='black'>{{ t(`export.previewAction.${r.action}`) }}</q-badge>
                        <span class='edd__grow text-grey-2 ellipsis'>{{ r.label }}</span>
                        <span class='text-grey-5 monospace'>{{ r.tracks }}</span>
                    </div>
                </div>
            </WlSection>

            <WlSection :title='t("export.lastSync")'>
                <template v-if='view.last'>
                    <ExportSyncSummary :summary='view.last' />
                    <div class='row wl-gap-sm'>
                        <q-btn
                            v-if='canRetry(view)' outline dense no-caps color='primary' icon='mdi-refresh'
                            :label='t("export.retryFailed", { n: view.last.failedKeys.length })'
                            data-test='export-retry' @click='syncDestination(d.id, true)'
                        />
                        <q-btn flat dense no-caps color='grey-4' icon='mdi-text-box-search-outline' :label='t("jobs.openLog")' data-test='export-log' @click='openSyncLog(view.last.jobId)' />
                    </div>
                </template>
                <div v-else class='text-caption text-grey-5'>{{ t('export.neverSynced') }}</div>
            </WlSection>

            <WlSection v-if='history.length > 1' :title='t("export.history")'>
                <div class='wl-stack-sm' data-test='export-history'>
                    <ExportSyncSummary v-for='h in history.slice(1)' :key='h.jobId + h.finishedAt' :summary='h' compact />
                </div>
            </WlSection>

            <WlSection :title='t("export.what")'>
                <div class='text-caption text-grey-3'>{{ selectionText }}</div>
            </WlSection>
        </div>
    </q-scroll-area>

    <WlDialog v-model='confirmDelete' size='sm' :title='t("export.delete")'>
        <div class='text-body2'>{{ t('export.deleteConfirm', { name: d.name }) }}</div>
        <template #actions>
            <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' v-close-popup />
            <q-btn unelevated no-caps color='red' :label='t("export.delete")' data-test='export-delete-confirm' @click='deleted' />
        </template>
    </WlDialog>
</div>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import type { DestinationView, ExportChangeKind, PreviewAction } from '../../generated/protocol';
import { canRetry, canSync, chosenPlaylists, KIND_ICON, STATE_LOOK } from '../../logic/export';
import { playlistState } from '../../scripts/playlists';
import { useI18n } from '../../scripts/i18n';
import {
    deleteDestination, editDestination, exportState, openSyncLog, previewDestination, stopSync, syncDestination,
} from '../../stores/export';
import { WlDialog, WlSection } from '../ui';
import ExportSyncSummary from './ExportSyncSummary.vue';

const props = defineProps<{ view: DestinationView }>();
const { t } = useI18n();
const confirmDelete = ref(false);

const CHANGE_ICON: Record<ExportChangeKind, string> = { added: 'mdi-plus', changed: 'mdi-pencil', removed: 'mdi-minus' };
const PREVIEW_COLOR: Record<PreviewAction, string> = { create: 'positive', update: 'primary', remove: 'red-4', keep: 'grey-6' };

const d = computed(() => props.view.destination);
const where = computed(() => (d.value.m3u
    ? d.value.m3u.folder
    : t('export.music.where', { folder: d.value.music?.folderName ?? '' })));
const stateText = computed(() => {
    const v = props.view;
    if (v.state === 'unavailable' && v.unavailable) return t(`export.unavailable.${v.unavailable}`);
    if (v.state === 'pending') return t('export.pendingN', { n: v.changes.length });
    return t(`export.state.${v.state}`);
});
const history = computed(() => exportState.value.history[d.value.id] ?? []);
const preview = computed(() => exportState.value.preview[d.value.id]);

const selectionText = computed(() => {
    const s = d.value.selection;
    const parts = s.library ? [t('export.library')] : [];
    if (s.playlists.kind === 'all') parts.push(t('export.allPlaylists'));
    if (s.playlists.kind === 'chosen') {
        const names = chosenPlaylists(s.playlists, playlistState.value.nodes).map(n => n.name);
        const list = names.length ? `: ${names.slice(0, 8).join(', ')}${names.length > 8 ? '…' : ''}` : '';
        parts.push(t('export.selectionHint.count', { n: names.length }) + list);
    }
    return parts.join(' + ');
});

function trackCounts(before: number | null, now: number | null): string {
    if (before === null) return String(now ?? 0);
    if (now === null) return String(before);
    return `${before} → ${now}`;
}

function deleted() {
    confirmDelete.value = false;
    deleteDestination(d.value.id);
}
</script>

<style scoped>
.edd { min-height: 0; height: 100%; }
.edd__head { border-bottom: 1px solid rgba(255, 255, 255, 0.06); }
.edd__title { min-width: 0; flex: 1 1 auto; }
.edd__grow { min-width: 0; flex: 1 1 auto; }
</style>
