<!-- What a screen or panel shows when it has nothing yet: an icon, a sentence and the action that
     fills it.
     <WlEmptyState icon='mdi-folder-music-outline' title='No library folders' text='Add one…'>
         <template #actions><q-btn … /></template>
     </WlEmptyState>
     Props: icon, title, text. Slot: actions. -->
<template>
<div class='wl-empty'>
    <div v-if='icon' class='wl-empty__icon'><WlIcon :name='icon' size='lg' /></div>
    <div class='wl-empty__title'>{{ title }}</div>
    <div v-if='text' class='wl-empty__text'>{{ text }}</div>
    <div v-if='$slots.actions' class='wl-empty__actions'><slot name='actions' /></div>
</div>
</template>

<script lang='ts' setup>
import WlIcon from './WlIcon.vue';

withDefaults(defineProps<{
    title: string;
    icon?: string;
    text?: string;
}>(), { icon: undefined, text: undefined });
</script>

<style scoped>
.wl-empty {
    display: flex; flex-direction: column; align-items: center; gap: var(--space-3);
    padding: var(--space-7) var(--space-5); text-align: center; min-width: 0;
}
.wl-empty__icon {
    display: grid; place-items: center; width: calc(2 * var(--control-h)); height: calc(2 * var(--control-h));
    margin-bottom: var(--space-2); border-radius: 50%; background: var(--bg-3); color: var(--text-2);
}
.wl-empty__title { font-size: var(--fs-lg); font-weight: 600; letter-spacing: -0.01em; }
.wl-empty__text { max-width: var(--empty-text-w); font-size: var(--fs-base); color: var(--text-2); line-height: 1.5; }
.wl-empty__actions { display: flex; flex-wrap: wrap; justify-content: center; gap: var(--space-3); margin-top: var(--space-3); }
</style>
