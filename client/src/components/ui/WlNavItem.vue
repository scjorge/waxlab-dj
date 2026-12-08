<!-- One item of the sidebar (ADR 004): a link with an icon, a label and its state on the right (a
     count, a dot when something is pending, a ring while a job runs). Collapsed, only the icon
     shows, with the label as a tooltip.
     <WlNavItem to='/tag' icon='mdi-tag-outline' label='Studio' :active='true' />
     Props: to, icon, label, active, disabled, collapsed, count, dot (a tone: something pending),
     progress (0..1 or null: a job running; undefined: none). -->
<template>
<router-link v-slot='{ href, navigate }' :to='to' custom>
    <a
        :href='disabled ? undefined : href'
        class='wl-nav-item'
        :class='{ "wl-nav-item--active": active, "wl-nav-item--disabled": disabled, "wl-nav-item--collapsed": collapsed }'
        :aria-current='active ? "page" : undefined'
        :aria-disabled='disabled ? "true" : undefined'
        :aria-label='collapsed ? label : undefined'
        @click='disabled ? $event.preventDefault() : navigate($event)'
    >
        <WlIcon :name='icon' size='md' class='wl-nav-item__icon' />
        <span v-if='!collapsed' class='wl-nav-item__label ellipsis'>{{ label }}</span>
        <span v-if='!collapsed && progress !== undefined' class='wl-nav-item__end'><WlProgress :value='progress' variant='ring' /></span>
        <span v-else-if='!collapsed && count !== undefined' class='wl-nav-item__end wl-nav-item__count wl-num'>{{ count }}</span>
        <span v-if='dot' class='wl-nav-item__dot' :class='toneClass(dot)' />
        <q-tooltip v-if='collapsed' anchor='center right' self='center left'>{{ label }}</q-tooltip>
    </a>
</router-link>
</template>

<script lang='ts' setup>
import type { RouteLocationRaw } from 'vue-router';
import { toneClass, type Tone } from './tone';
import WlIcon from './WlIcon.vue';
import WlProgress from './WlProgress.vue';

withDefaults(defineProps<{
    to: RouteLocationRaw;
    icon: string;
    label: string;
    active?: boolean;
    disabled?: boolean;
    collapsed?: boolean;
    count?: number | string;
    dot?: Tone;
    progress?: number | null;
}>(), { active: false, disabled: false, collapsed: false, count: undefined, dot: undefined, progress: undefined });
</script>

<style scoped>
.wl-nav-item {
    position: relative; display: flex; align-items: center; gap: var(--space-4); min-width: 0;
    height: var(--control-h); padding: 0 var(--space-4); border-radius: var(--radius-sm);
    color: var(--text-2); font-size: var(--fs-base); font-weight: 500; text-decoration: none;
    transition: background var(--t-fast) var(--ease), color var(--t-fast) var(--ease);
}
.wl-nav-item:hover { background: var(--bg-hover); color: var(--text-1); }
.wl-nav-item:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.wl-nav-item--active, .wl-nav-item--active:hover {
    background: var(--bg-active); color: var(--text-1); box-shadow: inset 2px 0 0 var(--accent);
}
.wl-nav-item--active .wl-nav-item__icon { color: var(--accent); }
.wl-nav-item--disabled { opacity: 0.4; cursor: default; pointer-events: none; }
.wl-nav-item--collapsed { justify-content: center; padding: 0; }
.wl-nav-item__label { flex: 1 1 auto; min-width: 0; }
.wl-nav-item__end { flex-shrink: 0; display: inline-flex; }
.wl-nav-item__count { font-size: var(--fs-xs); color: var(--text-3); }
.wl-nav-item__dot {
    flex-shrink: 0; width: var(--space-3); height: var(--space-3); border-radius: 50%; background: var(--tone);
}
.wl-nav-item--collapsed .wl-nav-item__dot { position: absolute; top: var(--space-2); right: var(--space-2); width: var(--space-2); height: var(--space-2); }
</style>
