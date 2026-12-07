<!-- A placeholder while something loads: lines of text, rows of a list, or a block.
     <WlSkeleton variant='rows' :count='6' />
     Props: variant (text / rows / block), count (lines or rows, default 3). -->
<template>
<div class='wl-skeleton' :class='`wl-skeleton--${variant}`' aria-busy='true' aria-live='polite'>
    <template v-if='variant === "block"'><div class='wl-skeleton__shape wl-skeleton__block' /></template>
    <template v-else>
        <div v-for='i in count' :key='i' class='wl-skeleton__item'>
            <div v-if='variant === "rows"' class='wl-skeleton__shape wl-skeleton__art' />
            <div class='wl-skeleton__shape wl-skeleton__line' :class='{ "wl-skeleton__line--short": i === count && count > 1 }' />
        </div>
    </template>
</div>
</template>

<script lang='ts' setup>
withDefaults(defineProps<{
    variant?: 'text' | 'rows' | 'block';
    count?: number;
}>(), { variant: 'text', count: 3 });
</script>

<style scoped>
.wl-skeleton { display: flex; flex-direction: column; gap: var(--space-3); min-width: 0; }
.wl-skeleton__item { display: flex; align-items: center; gap: var(--space-4); }
.wl-skeleton--rows .wl-skeleton__item { height: var(--control-h); }
.wl-skeleton__shape { background: var(--bg-3); border-radius: var(--radius-sm); animation: wl-skeleton-pulse 1.4s ease-in-out infinite; }
.wl-skeleton__line { flex: 1 1 auto; height: var(--fs-base); }
.wl-skeleton__line--short { flex: 0 0 60%; }
.wl-skeleton__art { width: var(--control-h); height: var(--control-h); flex-shrink: 0; }
.wl-skeleton__block { width: 100%; height: calc(4 * var(--control-h)); border-radius: var(--radius-md); }
@keyframes wl-skeleton-pulse {
    50% { opacity: 0.5; }
}
@media (prefers-reduced-motion: reduce) {
    .wl-skeleton__shape { animation: none; }
}
</style>
