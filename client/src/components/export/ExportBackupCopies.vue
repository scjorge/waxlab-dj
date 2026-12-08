<!-- A backup's copy folders in its detail (spec docs/specs/backups.md): where each one stands
     (synced, new, drive not connected, another folder at its place) and what its removed-files
     folder holds on drives without a trash, with a button that empties them. -->
<template>
<WlCard :title='t("backup.copies")' data-test='backup-copies'>
    <div v-for='c in view.copies' :key='c.path' class='ebc__row' :class='toneClass(COPY_STATE_LOOK[c.state].tone)'>
        <WlIcon :name='COPY_STATE_LOOK[c.state].icon' size='sm' :tone='COPY_STATE_LOOK[c.state].tone' />
        <div class='ebc__text'>
            <WlPathText :value='c.path' />
            <span class='ebc__state'>{{ t(`backup.state.${c.state}`) }}</span>
            <span v-if='c.removedFiles' class='ebc__faint' data-test='backup-removed-folder'>
                {{ t('backup.removedFolder', { n: c.removedFiles, size: formatBytes(c.removedBytes) }) }}
            </span>
        </div>
    </div>
    <div v-if='removedFiles' class='ebc__actions'>
        <q-btn
            outline dense no-caps size='sm' color='negative' icon='mdi-delete-sweep-outline' :label='t("backup.emptyRemoved")'
            :disable='view.state === "running"' data-test='backup-empty-removed' @click='ask = true'
        />
    </div>
    <WlDialog v-model='ask' size='sm' :title='t("backup.emptyRemoved")'>
        <div class='text-body2'>{{ t('backup.emptyConfirm', { n: removedFiles }) }}</div>
        <template #actions>
            <q-btn flat no-caps color='wl-1' :label='t("common.cancel")' v-close-popup />
            <q-btn unelevated no-caps color='negative' :label='t("backup.emptyRemoved")' data-test='backup-empty-yes' @click='empty' />
        </template>
    </WlDialog>
</WlCard>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import type { DestinationView } from '../../generated/protocol';
import { COPY_STATE_LOOK } from '../../logic/backup';
import { formatBytes } from '../../logic/libraryDashboard';
import { useI18n } from '../../scripts/i18n';
import { emptyRemoved } from '../../stores/export';
import { WlCard, WlDialog, WlIcon, WlPathText } from '../ui';
import { toneClass } from '../ui/tone';

const props = defineProps<{ view: DestinationView }>();
const { t } = useI18n();
const ask = ref(false);
const removedFiles = computed(() => props.view.copies.reduce((n, c) => n + c.removedFiles, 0));

function empty() {
    ask.value = false;
    emptyRemoved(props.view.destination.id);
}
</script>

<style scoped>
.ebc__row { display: flex; align-items: flex-start; gap: var(--space-3); min-width: 0; padding: var(--space-2) 0; border-bottom: 1px solid var(--line); }
.ebc__row:last-of-type { border-bottom: 0; }
.ebc__text { display: flex; flex-direction: column; gap: var(--space-1); flex: 1 1 auto; min-width: 0; }
.ebc__state { font-size: var(--fs-sm); color: var(--tone); }
.ebc__faint { font-size: var(--fs-sm); color: var(--text-3); }
.ebc__actions { margin-top: var(--space-3); }
</style>
