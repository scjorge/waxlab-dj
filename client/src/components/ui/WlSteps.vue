<!-- The phases of a long job as a row of steps: done, active, pending, failed or skipped.
     <WlSteps :steps='[{ label: "Tracks", state: "done" }, { label: "Playlists", state: "active" }]' />
     Props: steps ({ label, state }[]). -->
<template>
<ol class='wl-steps'>
    <li v-for='(s, i) in steps' :key='i' class='wl-steps__step' :class='`wl-steps__step--${s.state}`'>
        <span class='wl-steps__dot'>
            <WlIcon v-if='ICONS[s.state]' :name='ICONS[s.state] ?? ""' size='sm' />
        </span>
        <span class='wl-steps__label ellipsis'>{{ s.label }}</span>
    </li>
</ol>
</template>

<script lang='ts' setup>
import type { Step, StepState } from '../../logic/uiDisplay';
import WlIcon from './WlIcon.vue';

defineProps<{ steps: Step[] }>();

const ICONS: Partial<Record<StepState, string>> = { done: 'mdi-check', error: 'mdi-close', skipped: 'mdi-minus' };
</script>

<style scoped>
.wl-steps { display: flex; gap: var(--space-3); margin: 0; padding: 0; list-style: none; min-width: 0; }
.wl-steps__step { display: flex; align-items: center; gap: var(--space-2); flex: 1 1 0; min-width: 0; color: var(--text-3); font-size: var(--fs-sm); }
/* A line between steps */
.wl-steps__step:not(:last-child)::after { content: ''; flex: 1 1 auto; min-width: var(--space-3); height: 1px; background: var(--line-strong); }
.wl-steps__dot {
    display: grid; place-items: center; flex-shrink: 0;
    width: var(--icon-md); height: var(--icon-md); border-radius: 50%;
    border: 1px solid var(--line-strong); color: var(--on-accent);
}
.wl-steps__label { min-width: 0; }
.wl-steps__step--done, .wl-steps__step--active { color: var(--text-1); }
.wl-steps__step--done .wl-steps__dot { background: var(--accent); border-color: var(--accent); }
.wl-steps__step--active .wl-steps__dot { border-color: var(--accent); box-shadow: 0 0 0 3px var(--accent-soft); }
.wl-steps__step--error { color: var(--err); }
.wl-steps__step--error .wl-steps__dot { background: var(--err); border-color: var(--err); }
.wl-steps__step--skipped .wl-steps__dot { color: var(--text-3); }
</style>
