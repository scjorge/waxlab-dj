<!-- The Library page: its sub-tabs (the collection, Export & Sync) over the one open. It takes the
     height between the header and the player bar; each tab fills it. -->
<template>
<div class='lib-tabs column no-wrap full-width' :style='{ height }'>
    <q-tabs dense no-caps inline-label active-color='primary' indicator-color='primary' align='left' class='lib-tabs__bar bg-darker text-grey-5'>
        <q-route-tab to='/library' exact icon='mdi-bookshelf' :label='t("library.tabCollection")' data-test='library-tab-collection' />
        <q-route-tab to='/library/export' icon='mdi-export-variant' :label='t("library.tabExport")' data-test='library-tab-export' />
    </q-tabs>
    <router-view />
</div>
</template>

<script lang='ts' setup>
import { onMounted, onUnmounted, ref } from 'vue';
import { useI18n } from '../scripts/i18n';

const { t } = useI18n();
const height = ref('calc(100vh - 150px)');

function updateHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const top = header ? header.getBoundingClientRect().height : 50;
    const bot = footer ? footer.getBoundingClientRect().height : 90;
    height.value = `${Math.max(240, Math.round(window.innerHeight - top - bot))}px`;
}

onMounted(() => {
    updateHeight();
    window.addEventListener('resize', updateHeight);
});
onUnmounted(() => window.removeEventListener('resize', updateHeight));
</script>

<style scoped>
.lib-tabs { overflow: hidden; }
.lib-tabs__bar { flex-shrink: 0; border-bottom: 1px solid rgba(255, 255, 255, 0.08); }
</style>
