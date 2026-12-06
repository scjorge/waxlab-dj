<!-- Fields side by side, spaced with `gap` instead of Quasar's gutters (whose negative margins
     scroll sideways inside a dialog body). docs/refactor/layout/01-target.md §2.
     <WlFormGrid :cols='2'>
         <q-select … /> <q-select … />
         <q-input class='wl-span-all' … />   (takes the whole row)
     </WlFormGrid>
     Props: cols (1 | 2 | 3, default 2), align ('start' | 'center', default start: fields with a
     hint below keep their tops in line).
     Narrow (a column under --wl-col-min, 120px: three fit in an md dialog): the columns wrap,
     down to one, with no media or container query, so it works the same in a dialog, a panel or
     a page. -->
<template>
<div class='wl-form-grid' :class='`wl-form-grid--${align}`' :style='{ "--wl-cols": cols }'>
    <slot />
</div>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{
    cols?: 1 | 2 | 3;
    align?: 'start' | 'center';
}>(), { cols: 2, align: 'start' });
</script>

<style scoped>
/* `cols` columns while each is at least --wl-col-min wide, fewer when it doesn't fit */
.wl-form-grid {
    --wl-col-min: 120px;
    display: grid;
    gap: var(--form-gap);
    min-width: 0;
    grid-template-columns: repeat(
        auto-fill,
        minmax(max(var(--wl-col-min), calc((100% - (var(--wl-cols) - 1) * var(--form-gap)) / var(--wl-cols))), 1fr)
    );
}
.wl-form-grid > :deep(*) { min-width: 0; }
.wl-form-grid--start { align-items: start; }
.wl-form-grid--center { align-items: center; }
</style>
