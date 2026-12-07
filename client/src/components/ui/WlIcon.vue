<!-- An icon in one of the three token sizes and a tone (ADR 005). Material Design Icons, outline
     variants preferred.
     <WlIcon name='mdi-folder-outline' size='md' tone='accent' />
     Props: name, size (sm 16 / md 20 / lg 24, default md), tone (default inherits the text colour),
     label (read by screen readers; without it the icon is decorative). -->
<template>
<q-icon
    :name='name'
    class='wl-icon'
    :class='[`wl-icon--${size}`, tone ? toneClass(tone) : null, { "wl-icon--toned": !!tone }]'
    :aria-label='label'
    :aria-hidden='label ? undefined : "true"'
    :role='label ? "img" : undefined'
/>
</template>

<script lang='ts' setup>
import { toneClass, type Tone } from './tone';

withDefaults(defineProps<{
    name: string;
    size?: 'sm' | 'md' | 'lg';
    tone?: Tone;
    label?: string;
}>(), { size: 'md', tone: undefined, label: undefined });
</script>

<style scoped>
.wl-icon { flex-shrink: 0; }
.wl-icon--sm { font-size: var(--icon-sm); }
.wl-icon--md { font-size: var(--icon-md); }
.wl-icon--lg { font-size: var(--icon-lg); }
.wl-icon--toned { color: var(--tone); }
</style>
