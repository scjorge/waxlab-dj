<!-- A small pill: a neutral tag, an active filter, or a removable choice.
     <WlChip label='House' />  ·  <WlChip label='8A' clickable :selected='on' @click='on = !on' />
     Props: label, icon, selected (accent look), clickable (a button: emits click), removable
     (a close button: emits remove), tone (the colour of a non-selected chip's icon). -->
<template>
<component
    :is='clickable ? "button" : "span"'
    class='wl-chip'
    :class='{ "wl-chip--selected": selected, "wl-chip--clickable": clickable }'
    :type='clickable ? "button" : undefined'
    :aria-pressed='clickable ? selected : undefined'
    @click='clickable && emit("click")'
>
    <WlIcon v-if='icon' :name='icon' size='sm' :tone='selected ? undefined : tone' />
    <span class='wl-chip__label ellipsis'>{{ label }}</span>
    <button
        v-if='removable'
        type='button'
        class='wl-chip__remove'
        :aria-label='t("common.remove")'
        data-test='wl-chip-remove'
        @click.stop='emit("remove")'
    >
        <WlIcon name='mdi-close' size='sm' />
    </button>
</component>
</template>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';
import type { Tone } from './tone';
import WlIcon from './WlIcon.vue';

withDefaults(defineProps<{
    label: string;
    icon?: string;
    selected?: boolean;
    clickable?: boolean;
    removable?: boolean;
    tone?: Tone;
}>(), { icon: undefined, selected: false, clickable: false, removable: false, tone: undefined });

const emit = defineEmits<{ click: []; remove: [] }>();
const { t } = useI18n();
</script>

<style scoped>
.wl-chip {
    display: inline-flex; align-items: center; gap: var(--space-2); max-width: 100%; min-width: 0;
    height: var(--control-h-sm); padding: 0 var(--space-4); border: 0; border-radius: var(--radius-pill);
    background: var(--bg-3); color: var(--text-2); font-size: var(--fs-sm); font-weight: 500;
    transition: background var(--t-fast) var(--ease), color var(--t-fast) var(--ease);
}
.wl-chip__label { min-width: 0; }
.wl-chip--clickable { cursor: pointer; }
.wl-chip--clickable:hover { background: var(--line-strong); color: var(--text-1); }
.wl-chip--clickable:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
.wl-chip--selected, .wl-chip--selected:hover { background: var(--accent-soft); color: var(--accent); }
.wl-chip__remove {
    display: grid; place-items: center; margin-right: calc(-1 * var(--space-2)); padding: 0;
    border: 0; border-radius: 50%; background: transparent; color: inherit; cursor: pointer; opacity: 0.7;
}
.wl-chip__remove:hover { opacity: 1; }
</style>
