<!-- The Library pages (the collection, Export & Sync): each is its own item of the sidebar (ADR 004),
     so no sub-tabs. It takes the height between the header and the player bar; each page fills it. -->
<template>
<div class='lib-tabs column no-wrap full-width' :style='{ height }'>
    <router-view />
</div>
</template>

<script lang='ts' setup>
import { onMounted, onUnmounted, ref } from 'vue';

const height = ref('calc(100vh - 150px)');

function updateHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const top = header ? header.getBoundingClientRect().height : 50;
    const bot = footer ? footer.getBoundingClientRect().height : 90;
    height.value = `${Math.max(240, Math.round(window.innerHeight - top - bot))}px`;
}

// The player bar grows a second row on a narrow window, after the page opened: follow the header
// and the footer themselves, or the page would be taller than its room and scroll as a whole
// (the folder panel along with the overview)
let observer: ResizeObserver | null = null;
onMounted(() => {
    updateHeight();
    window.addEventListener('resize', updateHeight);
    observer = new ResizeObserver(updateHeight);
    for (const sel of ['.q-header', '.q-footer']) {
        const el = document.querySelector(sel);
        if (el) observer.observe(el);
    }
});
onUnmounted(() => {
    window.removeEventListener('resize', updateHeight);
    observer?.disconnect();
});
</script>

<style scoped>
.lib-tabs { overflow: hidden; }
</style>
