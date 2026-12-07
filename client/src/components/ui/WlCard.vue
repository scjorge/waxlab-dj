<!-- A surface: padding, radius and the card shadow from the tokens (ADR 005).
     <WlCard title='Destinations' icon='mdi-export'> … <template #extra>…</template></WlCard>
     Props: title, icon, caption (under the title), variant (default: raised surface; hero: a
     highlighted card with the accent glow; flat: no border or shadow, for nesting), padding
     (sm / md / lg / none, default md). Slots: default, extra (right of the title). -->
<template>
<section class='wl-card' :class='[`wl-card--${variant}`, `wl-card--pad-${padding}`]'>
    <header v-if='title || $slots.extra' class='wl-card__header'>
        <WlIcon v-if='icon' :name='icon' size='md' tone='accent' />
        <div class='wl-card__titles'>
            <div v-if='title' class='wl-card__title ellipsis'>{{ title }}</div>
            <div v-if='caption' class='wl-card__caption ellipsis'>{{ caption }}</div>
        </div>
        <div v-if='$slots.extra' class='wl-card__extra'><slot name='extra' /></div>
    </header>
    <slot />
</section>
</template>

<script lang='ts' setup>
import WlIcon from './WlIcon.vue';

withDefaults(defineProps<{
    title?: string;
    icon?: string;
    caption?: string;
    variant?: 'default' | 'hero' | 'flat';
    padding?: 'none' | 'sm' | 'md' | 'lg';
}>(), { title: undefined, icon: undefined, caption: undefined, variant: 'default', padding: 'md' });
</script>

<style scoped>
.wl-card {
    display: flex; flex-direction: column; gap: var(--space-4); min-width: 0;
    background: var(--bg-2); border: 1px solid var(--line); border-radius: var(--radius-lg);
    box-shadow: var(--shadow-1);
}
.wl-card > :deep(*) { min-width: 0; }
.wl-card--hero {
    background: linear-gradient(180deg, var(--bg-active), var(--bg-2) 60%);
    border-color: var(--accent-soft);
}
.wl-card--flat { background: var(--bg-1); box-shadow: none; }
.wl-card--pad-none { padding: 0; }
.wl-card--pad-sm { padding: var(--space-4); }
.wl-card--pad-md { padding: var(--space-5); }
.wl-card--pad-lg { padding: var(--space-6); }
.wl-card__header { display: flex; align-items: center; gap: var(--space-3); min-width: 0; }
.wl-card__titles { flex: 1 1 auto; min-width: 0; }
.wl-card__title { font-size: var(--fs-md); font-weight: 600; letter-spacing: -0.01em; }
.wl-card__caption { font-size: var(--fs-sm); color: var(--text-2); }
.wl-card__extra { display: flex; align-items: center; gap: var(--space-2); flex-shrink: 0; }
</style>
