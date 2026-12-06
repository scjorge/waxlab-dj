<!-- Shown while the window is smaller than the app's minimum size (App.vue watches the size) -->
<template>
<WlDialog v-model='open' size='sm' persistent :title='t("app.warning")'>
    <div>{{ t('app.minSize') }}</div>
</WlDialog>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';
import { WlDialog } from '../ui';

const { t } = useI18n();
const open = defineModel<boolean>({ default: false });
</script>
