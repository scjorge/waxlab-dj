<!-- The in-app folder picker (Settings → non-native browser), opened by browse() in stores/app.ts -->
<template>
<WlDialog v-model='$1t.folderBrowser.value.open' size='md' :title='t("folder.title")'>
    <FolderBrowser v-if='$1t.folderBrowser.value.open' :base='$1t.folderBrowser.value.basePath' />
</WlDialog>
</template>

<script lang='ts' setup>
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import FolderBrowser from './FolderBrowser.vue';
import { WlDialog } from './ui';

const $1t = get1t();
const { t } = useI18n();
</script>
