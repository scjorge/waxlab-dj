<template>
<!-- One entry of a track's right-click menu: icon and label. `close` is how many menus a click
     closes (0 for an entry that opens a submenu); the slot takes a submenu, a chevron or a tooltip -->
<q-item clickable v-close-popup='close'>
    <q-item-section avatar style='min-width: 28px;'><q-icon :name='icon' :color='iconColor' size='xs' /></q-item-section>
    <q-item-section><slot name='label'>{{ label }}</slot></q-item-section>
    <slot />
</q-item>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{
    icon: string;
    label?: string;
    iconColor?: string;
    close?: number;
}>(), { close: 1, label: '', iconColor: undefined });
</script>
