<!-- A titled group of sidebar items (ADR 004). The title hides when the sidebar is collapsed.
     <WlSidebarGroup title='Library' :collapsed='c'><WlNavItem …/></WlSidebarGroup> -->
<template>
<div class='wl-sidebar-group' role='group' :aria-label='title'>
    <div v-if='!collapsed' class='wl-sidebar-group__title ellipsis'>{{ title }}</div>
    <div class='wl-sidebar-group__items'><slot /></div>
</div>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{ title: string; collapsed?: boolean }>(), { collapsed: false });
</script>

<style scoped>
.wl-sidebar-group { display: flex; flex-direction: column; gap: var(--space-2); min-width: 0; }
.wl-sidebar-group__title {
    padding: 0 var(--space-4); font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.06em;
    text-transform: uppercase; color: var(--text-3);
}
.wl-sidebar-group__items { display: flex; flex-direction: column; gap: var(--space-1); }
</style>
