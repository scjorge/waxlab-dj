<!-- A collapsible panel on the right of a screen (ADR 004): the details and actions of what is
     selected, in sections.
     <WlInspector v-model:open='open' :title='track.title' :subtitle='track.artist'>
         <WlSection title='File'> … </WlSection>
         <template #actions><q-btn … /></template>
     </WlInspector>
     Props: open (v-model; closed it is a thin strip with the button that opens it), title,
     subtitle, width (v-model, optional: px; given, its left edge drags to resize it, and
     update:width comes on release, to save it). Slots: default (the sections), actions (a row at the bottom), empty (nothing
     selected: shown when there is no title). -->
<template>
<aside
    ref='root'
    class='wl-inspector'
    :class='{ "wl-inspector--closed": !open, "wl-inspector--sized": open && dragged !== null }'
    :style='open && dragged !== null ? { "--insp-w": `${dragged}px` } : undefined'
    data-test='inspector'
>
    <div v-if='open && width !== undefined' class='wl-inspector__resizer' data-test='inspector-resizer' @mousedown.prevent='startResize' />
    <div class='wl-inspector__head'>
        <q-btn
            flat round dense
            color='wl-2'
            :icon='open ? "mdi-chevron-right" : "mdi-chevron-left"'
            :aria-label='open ? t("inspector.close") : t("inspector.open")'
            data-test='inspector-toggle'
            @click='emit("update:open", !open)'
        >
            <q-tooltip>{{ open ? t('inspector.close') : t('inspector.open') }}</q-tooltip>
        </q-btn>
        <div v-if='open && title' class='wl-inspector__titles'>
            <div class='wl-inspector__title ellipsis'>{{ title }}</div>
            <div v-if='subtitle' class='wl-inspector__subtitle ellipsis'>{{ subtitle }}</div>
        </div>
    </div>
    <template v-if='open'>
        <div class='wl-inspector__body'>
            <slot v-if='title' />
            <slot v-else name='empty' />
        </div>
        <div v-if='title && $slots.actions' class='wl-inspector__actions'><slot name='actions' /></div>
    </template>
</aside>
</template>

<script lang='ts' setup>
import { ref, watch } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { dragWidth } from '../../scripts/dragWidth';

const props = withDefaults(
    defineProps<{ open: boolean; title?: string; subtitle?: string; width?: number | null }>(),
    { title: '', subtitle: '', width: undefined },
);
const emit = defineEmits<{ 'update:open': [boolean]; 'update:width': [number] }>();
const { t } = useI18n();

const root = ref<HTMLElement | null>(null);
/** The width while and after dragging; null keeps the responsive default */
const dragged = ref<number | null>(props.width ?? null);
watch(() => props.width, w => { dragged.value = w ?? null; });

function startResize(e: MouseEvent) {
    const start = root.value?.getBoundingClientRect().width ?? 0;
    // Dragging the left edge left widens it; at most half the window
    dragWidth(e, {
        start, min: 220, max: Math.max(220, window.innerWidth / 2), grow: -1,
        set: w => { dragged.value = Math.round(w); window.dispatchEvent(new Event('panelresize')); },
        done: () => { if (dragged.value !== null) emit('update:width', dragged.value); },
    });
}
</script>

<style scoped>
.wl-inspector {
    position: relative;
    display: flex;
    flex-direction: column;
    flex: 0 0 auto;
    /* It narrows with the window, between 240 and 320 px */
    width: clamp(calc(7.5 * var(--space-7)), 20vw, calc(10 * var(--space-7)));
    min-height: 0;
    background: var(--bg-1);
    border-left: 1px solid var(--line);
    transition: width var(--t-med) var(--ease);
}
/* A width the user dragged to (--insp-w), never more than half the window */
.wl-inspector--sized { width: min(var(--insp-w), 50vw); transition: none; }
.wl-inspector__resizer {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    width: var(--space-2);
    cursor: col-resize;
    z-index: 3;
}
.wl-inspector__resizer:hover { background: var(--accent-soft); }
.wl-inspector--closed {
    width: calc(var(--control-h) + 2 * var(--space-2));
}
.wl-inspector__head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-2);
    min-width: 0;
}
.wl-inspector__titles { min-width: 0; }
.wl-inspector__title {
    font-size: var(--fs-lg);
    font-weight: 600;
    color: var(--text-1);
}
.wl-inspector__subtitle {
    font-size: var(--fs-sm);
    color: var(--text-2);
}
.wl-inspector__body {
    flex: 1 1 auto;
    min-height: 0;
    overflow-y: auto;
    overflow-x: hidden;
    padding: 0 var(--space-4) var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--section-gap);
}
.wl-inspector__actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    padding: var(--space-3) var(--space-4);
    border-top: 1px solid var(--line);
}
</style>
