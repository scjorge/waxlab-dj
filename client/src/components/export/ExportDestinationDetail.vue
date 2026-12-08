<!-- One destination in full: a hero card with Sync now / Stop / Edit / Delete and where it stands;
     stat cards; what changed since the last sync (and a preview of what a sync would do); the last
     sync with its problems, Retry failed and its log; the history of its last syncs; what it exports. -->
<template>
<!-- The content as wide as the panel, never as its widest text (a long path or name), which made
     the whole page scroll sideways and the cards run out of their column -->
<q-scroll-area class='edd' data-test='export-detail' :content-style='FIT' :content-active-style='FIT'>
    <div class='edd__body'>
        <WlCard variant='hero' padding='lg'>
            <div class='edd__head'>
                <div class='edd__tile'><WlIcon :name='KIND_ICON[d.kind]' size='lg' /></div>
                <div class='edd__title'>
                    <span class='edd__name ellipsis'>{{ d.name }}</span>
                    <span class='edd__where ellipsis'>{{ where }}</span>
                </div>
                <div class='edd__actions'>
                    <q-btn
                        outline no-caps color='wl-2' icon='mdi-pencil-outline' :label='t("export.edit")'
                        :disable='view.state === "running"' data-test='export-edit' @click='editDestination(view)'
                    />
                    <q-btn
                        v-if='view.state === "running"'
                        unelevated no-caps color='negative' icon='mdi-stop' :label='t("export.stop")'
                        data-test='export-stop' @click='stopSync'
                    />
                    <q-btn
                        v-else
                        unelevated no-caps color='primary' text-color='black' icon='mdi-sync' :label='t("export.syncNow")'
                        :disable='!canSync(view)' data-test='export-sync' @click='syncDestination(d.id)'
                    />
                    <q-btn flat round dense icon='mdi-delete-outline' color='red-4' :disable='view.state === "running"' data-test='export-delete' @click='confirmDelete = true'>
                        <q-tooltip>{{ t('export.delete') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>
            <div class='edd__state' :class='toneClass(STATE_TONE[view.state])' data-test='export-state'>
                <WlIcon :name='STATE_LOOK[view.state].icon' size='sm' :tone='STATE_TONE[view.state]' />
                <span class='edd__state-text'>{{ stateText }}</span>
                <q-btn
                    v-if='view.runningJob' flat dense no-caps size='sm' color='primary' :label='t("jobs.openLog")'
                    @click='openSyncLog(view.runningJob)'
                />
            </div>
            <WlProgress v-if='view.state === "running"' :value='null' />
            <div v-if='view.missingChoices.length' class='edd__warn'>
                {{ t('export.missingChoices', { n: view.missingChoices.length }) }}
            </div>
        </WlCard>

        <div class='edd__stats'>
            <WlCard v-for='s in stats' :key='s.key' padding='md'>
                <WlStat :label='s.label' :value='s.value' :caption='s.caption' :tone='s.tone' size='lg' />
            </WlCard>
        </div>

        <div class='edd__grid'>
            <ExportBackupPreview v-if='d.backup' :id='d.id' :busy='!canSync(view)' />
            <WlCard v-else :title='t("export.changesTitle")'>
                <template #extra>
                    <q-btn flat dense no-caps size='sm' color='wl-1' icon='mdi-eye-outline' :label='t("export.preview")' data-test='export-preview' @click='previewDestination(d.id)' />
                </template>
                <div v-if='view.changes.length' data-test='export-changes'>
                    <ExportActionRow
                        v-for='c in view.changes.slice(0, 12)' :key='c.key'
                        :action='CHANGE_ACTION[c.kind]' :label='c.label' :count='trackCounts(c.tracksBefore, c.tracksNow)'
                    />
                    <div v-if='view.changes.length > 12' class='edd__faint'>{{ t('export.moreChanges', { n: view.changes.length - 12 }) }}</div>
                </div>
                <div v-else class='edd__faint'>{{ t('export.noChanges') }}</div>
                <div v-if='preview' data-test='export-preview-rows'>
                    <div class='edd__label'>{{ t('export.preview') }}</div>
                    <div v-if='preview.length === 0' class='edd__faint'>{{ t('export.previewEmpty') }}</div>
                    <ExportActionRow v-for='(r, i) in preview' :key='i' :action='r.action' :label='r.label' :count='r.tracks' />
                </div>
            </WlCard>

            <WlCard :title='t("export.lastSync")'>
                <template v-if='view.last'>
                    <ExportSyncSummary :summary='view.last' />
                    <div class='edd__row'>
                        <q-btn
                            v-if='canRetry(view)' outline dense no-caps size='sm' color='primary' icon='mdi-refresh'
                            :label='t("export.retryFailed", { n: view.last.failedKeys.length })'
                            data-test='export-retry' @click='syncDestination(d.id, true)'
                        />
                        <q-btn flat dense no-caps size='sm' color='wl-1' icon='mdi-text-box-search-outline' :label='t("jobs.openLog")' data-test='export-log' @click='openSyncLog(view.last.jobId)' />
                        <q-btn
                            v-if='d.kind === "appleMusic"' flat dense no-caps size='sm' color='wl-1' icon='mdi-playlist-check'
                            :label='t("export.music.fullCheck")' :disable='!canSync(view)' data-test='export-full-check'
                            @click='syncDestination(d.id, false, true)'
                        >
                            <q-tooltip>{{ t('export.music.fullCheckTip') }}</q-tooltip>
                        </q-btn>
                    </div>
                </template>
                <div v-else class='edd__faint'>{{ t('export.neverSynced') }}</div>
            </WlCard>

            <WlCard v-if='history.length > 1' :title='t("export.history")'>
                <WlTimeline :items='timeline' data-test='export-history' />
            </WlCard>

            <ExportBackupCopies v-if='d.backup' :view='view' />
            <WlCard v-else :title='t("export.what")'>
                <div class='edd__muted'>{{ selectionText }}</div>
            </WlCard>
        </div>
    </div>

    <WlDialog v-model='confirmDelete' size='sm' :title='t("export.delete")'>
        <div class='text-body2'>{{ t('export.deleteConfirm', { name: d.name }) }}</div>
        <template #actions>
            <q-btn flat no-caps color='wl-1' :label='t("common.cancel")' v-close-popup />
            <q-btn unelevated no-caps color='negative' :label='t("export.delete")' data-test='export-delete-confirm' @click='deleted' />
        </template>
    </WlDialog>
</q-scroll-area>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import type { DestinationView } from '../../generated/protocol';
import {
    canRetry, canSync, CHANGE_ACTION, chosenPlaylists, destinationStats, KIND_ICON, RESULT_TONE, STATE_LOOK, STATE_TONE,
    summaryCounts, syncWhen,
} from '../../logic/export';
import { playlistState } from '../../scripts/playlists';
import { useI18n } from '../../scripts/i18n';
import {
    deleteDestination, editDestination, exportState, openSyncLog, previewDestination, stopSync, syncDestination,
} from '../../stores/export';
import { WlCard, WlDialog, WlIcon, WlProgress, WlStat, WlTimeline, type Tone } from '../ui';
import { toneClass } from '../ui/tone';
import type { TimelineItem } from '../ui/WlTimeline.vue';
import { backupStats } from '../../logic/backup';
import ExportActionRow from './ExportActionRow.vue';
import ExportBackupCopies from './ExportBackupCopies.vue';
import ExportBackupPreview from './ExportBackupPreview.vue';
import ExportSyncSummary from './ExportSyncSummary.vue';

const props = defineProps<{ view: DestinationView }>();
const { t, locale } = useI18n();
const confirmDelete = ref(false);
const FIT = { width: '100%', minWidth: '0' };

const d = computed(() => props.view.destination);
const where = computed(() => {
    if (d.value.m3u) return d.value.m3u.folder;
    if (d.value.backup) return t('backup.where', { reference: d.value.backup.reference, n: d.value.backup.copies.length });
    return t('export.music.where', { folder: d.value.music?.folderName ?? '' });
});
const stateText = computed(() => {
    const v = props.view;
    if (v.state === 'unavailable' && v.unavailable) return t(`export.unavailable.${v.unavailable}`);
    if (v.state === 'pending') return t('export.pendingN', { n: v.changes.length });
    return t(`export.state.${v.state}`);
});
const history = computed(() => exportState.value.history[d.value.id] ?? []);
const preview = computed(() => exportState.value.preview[d.value.id]);

const stats = computed(() => {
    const s = destinationStats(props.view);
    const pending = props.view.changes.length;
    const card = (key: string, value: number | null, caption: string, tone: Tone = 'default') => ({
        key, label: t(`export.stat.${key}`), value: value ?? '—', caption, tone,
    });
    if (d.value.backup) {
        const b = backupStats(props.view);
        return [
            card('files', b.files, t('export.stat.filesCaption')),
            card('changed', b.changed, t('export.stat.changedCaption')),
            card('problems', b.problems, t('export.stat.backupProblemsCaption'), b.problems ? 'warn' : b.problems === 0 ? 'ok' : 'default'),
            card('removedKept', b.removedFiles, t('export.stat.removedKeptCaption')),
        ];
    }
    return [
        card('pending', pending, t('export.stat.pendingCaption'), pending ? 'warn' : 'default'),
        card('playlists', s.playlists, t('export.stat.playlistsCaption')),
        card('tracks', s.tracks, t('export.stat.tracksCaption')),
        card('problems', s.problems, t('export.stat.problemsCaption'), s.problems ? 'warn' : s.problems === 0 ? 'ok' : 'default'),
    ];
});

// The syncs before the last one (the last is shown in full above)
const timeline = computed<TimelineItem[]>(() => history.value.slice(1).map(h => ({
    id: h.jobId + h.finishedAt,
    title: t(`export.result.${h.result}`) + (h.retry ? ` · ${t('export.retryBadge')}` : ''),
    caption: summaryCounts(h).map(c => t(`export.count.${c.key}`, { n: c.n })).join(' · ') || t('export.count.nothing'),
    time: syncWhen(h, locale.value),
    tone: RESULT_TONE[h.result],
})));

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
.edd { height: 100%; }
.edd :deep(.q-scrollarea__content) { max-width: 100%; }
.edd__body { display: flex; flex-direction: column; gap: var(--space-5); padding: var(--space-6); min-width: 0; }
.edd__head { display: flex; align-items: center; gap: var(--space-5); min-width: 0; }
/* The destination's tile: twice a control's height, like the artwork of a track */
.edd__tile {
    display: grid; place-items: center; flex-shrink: 0;
    width: calc(2 * var(--control-h)); height: calc(2 * var(--control-h)); border-radius: var(--radius-lg);
    background: linear-gradient(135deg, var(--accent), var(--wave-low)); color: var(--on-accent);
    box-shadow: 0 8px 24px var(--accent-soft);
}
.edd__title { display: flex; flex-direction: column; gap: var(--space-1); flex: 1 1 auto; min-width: 0; }
.edd__name { font-size: var(--fs-2xl); font-weight: 600; letter-spacing: -0.02em; }
.edd__where { font-size: var(--fs-base); color: var(--text-2); }
.edd__actions { display: flex; align-items: center; gap: var(--space-3); flex-shrink: 0; }
.edd__state { display: flex; align-items: center; gap: var(--space-3); min-width: 0; color: var(--tone); }
.edd__state-text { font-size: var(--fs-base); font-weight: 500; }
.edd__warn { font-size: var(--fs-sm); color: var(--warn); }
.edd__stats { display: grid; grid-template-columns: repeat(auto-fit, minmax(var(--menu-sm), 1fr)); gap: var(--space-5); }
.edd__grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(var(--dialog-sm), 100%), 1fr)); gap: var(--space-5); align-items: start; }
/* A grid cell is as wide as its column, never as its widest text (a long path or cause) */
.edd__grid > * { min-width: 0; }
.edd__row { display: flex; flex-wrap: wrap; gap: var(--space-3); }
.edd__label { margin-top: var(--space-4); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-3); }
.edd__faint { font-size: var(--fs-sm); color: var(--text-3); }
.edd__muted { font-size: var(--fs-base); color: var(--text-2); }
</style>
