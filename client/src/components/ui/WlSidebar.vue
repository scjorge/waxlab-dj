<!-- The app's left column (ADR 004): a header (the logo), groups of items with a small title, and a
     footer. Collapsed it is only as wide as an icon column.
     <WlSidebar :collapsed='c'><template #header>…</template><WlSidebarGroup …/>…</WlSidebar>
     Props: collapsed. Slots: header, default (the groups), footer. -->
<template>
<nav class='wl-sidebar' :class='{ "wl-sidebar--collapsed": collapsed }' :aria-label='label'>
    <div v-if='$slots.header' class='wl-sidebar__header'><slot name='header' /></div>
    <div class='wl-sidebar__groups'><slot /></div>
    <div v-if='$slots.footer' class='wl-sidebar__footer'><slot name='footer' /></div>
</nav>
</template>

<script lang='ts' setup>
import { onUnmounted, watchEffect } from 'vue';

const props = withDefaults(defineProps<{ collapsed?: boolean; label?: string }>(), { collapsed: false, label: undefined });

// Centred dialogs move right by half its width (style/app.scss), so they sit over the content
const root = document.documentElement.style;
watchEffect(() => root.setProperty('--dialog-shift', `calc(var(${props.collapsed ? '--sidebar-w-collapsed' : '--sidebar-w'}) / 2)`));
onUnmounted(() => root.removeProperty('--dialog-shift'));
</script>

<style scoped>
.wl-sidebar {
    display: flex; flex-direction: column; flex-shrink: 0; height: 100%; min-height: 0;
    width: var(--sidebar-w); background: var(--bg-1); border-right: 1px solid var(--line);
    transition: width var(--t-med) var(--ease);
}
.wl-sidebar--collapsed { width: var(--sidebar-w-collapsed); }
.wl-sidebar__header { display: flex; align-items: center; height: var(--topbar-h); padding: 0 var(--space-4); flex-shrink: 0; }
.wl-sidebar__groups {
    display: flex; flex-direction: column; gap: var(--space-5); flex: 1 1 auto; min-height: 0;
    padding: var(--space-4) var(--space-3); overflow-x: hidden; overflow-y: auto;
}
.wl-sidebar__footer { padding: var(--space-3); border-top: 1px solid var(--line); flex-shrink: 0; }
</style>
