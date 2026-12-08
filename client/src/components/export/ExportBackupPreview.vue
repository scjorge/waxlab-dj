<!-- What a backup's next sync does (spec docs/specs/backups.md): per copy, the files it copies,
     updates, renames and removes, and why a copy waits for the user's word (a first sync over
     other files, many removals, another folder at its place). "Confirm and sync" lets those go
     ahead; the files to remove are listed first so they can be checked. -->
<template>
<WlCard :title='t("export.changesTitle")' data-test='backup-preview'>
    <template #extra>
        <q-btn flat dense no-caps size='sm' color='wl-1' icon='mdi-eye-outline' :label='t("export.preview")' data-test='export-preview' @click='previewDestination(id)' />
    </template>
    <div v-if='!preview' class='edd-faint'>{{ t('backup.previewHint') }}</div>
    <div v-else-if='preview.refused' class='ebp__refused' data-test='backup-preview-refused'>{{ t(`export.cause.${preview.refused}`, { n: 1 }) }}</div>
    <template v-else>
        <div v-for='c in preview.copies' :key='c.path' class='ebp__copy' data-test='backup-preview-copy'>
            <WlPathText :value='c.path' />
            <div v-if='c.state === "unplugged"' class='ebp__faint'>{{ t('backup.state.unplugged') }}</div>
            <div v-else-if='c.error' class='ebp__warn'>{{ c.error }}</div>
            <template v-else>
                <div class='ebp__counts'>
                    <span v-if='nothingToDo(c)' class='ebp__faint'>{{ t('export.previewEmpty') }}</span>
                    <WlChip v-for='n in counts(c)' :key='n.key' :label='t(`backup.count.${n.key}`, { n: n.n })' :tone='n.tone' />
                </div>
                <div v-if='c.confirm' class='ebp__warn' data-test='backup-confirm-reason'>{{ t(`backup.confirm.${c.confirm}`) }}</div>
                <div v-if='c.collisions' class='ebp__warn'>{{ t('export.cause.nameCollision', { n: c.collisions }) }}</div>
                <ExportActionRow v-for='(s, i) in c.samples.slice(0, 20)' :key='i' :action='s.action' :label='s.path' count='' />
                <div v-if='c.samples.length > 20' class='ebp__faint'>{{ t('export.moreChanges', { n: c.samples.length - 20 }) }}</div>
            </template>
        </div>
        <div v-if='waiting.length' class='ebp__actions'>
            <q-btn
                unelevated no-caps color='amber-5' text-color='black' icon='mdi-check' :label='t("backup.confirmSync")'
                :disable='busy' data-test='backup-confirm-sync' @click='syncDestination(id, false, false, true)'
            />
        </div>
    </template>
</WlCard>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import type { BackupCopyPreview } from '../../generated/protocol';
import { nothingToDo, waitingCopies } from '../../logic/backup';
import { useI18n } from '../../scripts/i18n';
import { exportState, previewDestination, syncDestination } from '../../stores/export';
import { WlCard, WlChip, WlPathText, type Tone } from '../ui';
import ExportActionRow from './ExportActionRow.vue';

const props = defineProps<{ id: string; busy: boolean }>();
const { t } = useI18n();
const preview = computed(() => exportState.value.backupPreview[props.id]);
const waiting = computed(() => waitingCopies(preview.value?.copies ?? []));

const KEYS: { key: 'create' | 'update' | 'rename' | 'remove' | 'unchanged'; tone: Tone }[] = [
    { key: 'create', tone: 'ok' },
    { key: 'update', tone: 'accent' },
    { key: 'rename', tone: 'accent' },
    { key: 'remove', tone: 'err' },
    { key: 'unchanged', tone: 'faint' },
];

function counts(c: BackupCopyPreview) {
    return KEYS.map(k => ({ ...k, n: c[k.key] })).filter(k => k.n > 0);
}
</script>

<style scoped>
.ebp__copy { display: flex; flex-direction: column; gap: var(--space-2); min-width: 0; padding: var(--space-3) 0; border-bottom: 1px solid var(--line); }
.ebp__copy:last-of-type { border-bottom: 0; }
.ebp__counts { display: flex; flex-wrap: wrap; gap: var(--space-2); }
.ebp__warn, .ebp__refused { font-size: var(--fs-sm); color: var(--warn); }
.ebp__faint, .edd-faint { font-size: var(--fs-sm); color: var(--text-3); }
.ebp__actions { margin-top: var(--space-4); }
</style>
