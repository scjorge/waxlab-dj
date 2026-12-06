<!-- A labeled group inside a dialog body: a small caption title ("Normalize", "Render") and its
     content, --form-gap apart. docs/refactor/layout/01-target.md §2.
     <WlSection :title='title'> … </WlSection>
     Props: title, collapsible (a q-expansion-item, closed until opened), open (starts open when
     collapsible). -->
<template>
<q-expansion-item
    v-if='collapsible'
    class='wl-section'
    dense dense-toggle
    :default-opened='open'
    :label='title'
    header-class='text-caption text-grey-5 q-px-none'
>
    <div class='wl-section__body wl-section__body--collapsible'>
        <slot />
    </div>
</q-expansion-item>
<div v-else class='wl-section wl-section__body'>
    <div class='wl-section__title text-caption text-grey-5'>{{ title }}</div>
    <slot />
</div>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{
    title: string;
    collapsible?: boolean;
    open?: boolean;
}>(), { collapsible: false, open: false });
</script>

<style scoped>
.wl-section { min-width: 0; }
.wl-section__body { display: flex; flex-direction: column; gap: var(--form-gap); min-width: 0; }
.wl-section__body > :deep(*) { min-width: 0; }
.wl-section__body--collapsible { padding-top: var(--space-2); }
</style>
