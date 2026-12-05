<template>
<!-- The files a QuickTag tool failed on (the first 300), with each error -->
<div v-if='log.length' class='qt-tool-log q-pa-sm bg-darker rounded-borders'>
    <div class='text-caption text-warning text-bold q-mb-xs'>{{ t('qt.toolLog.failed', { count: log.length }) }}</div>
    <div v-for='(e, i) in log.slice(0, 300)' :key='"tl" + i' class='text-caption ellipsis' :title='`${e.path}\n${e.error}`'>
        <span class='text-grey-3'>{{ e.path.split(/[\\/]/).pop() }}</span>
        <span class='text-red-4 q-ml-xs'>{{ e.error }}</span>
    </div>
</div>
</template>

<script lang='ts' setup>
import { useI18n } from '../../../scripts/i18n';

const { t } = useI18n();

defineProps<{
    log: { path: string, error: string }[];
}>();
</script>
