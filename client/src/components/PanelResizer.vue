<template>
<!-- Edge of a side panel: drag to resize, button to hide / show -->
<div
    class='panel-resizer' :class='[`panel-resizer-${side}`, { "panel-resizer-dragging": dragging, "panel-resizer-hidden": panel.hidden }]'
    @pointerdown='start'
>
    <q-btn round dense unelevated size='xs' color='dark' text-color='grey-4' class='panel-resizer-btn' :icon='icon' @pointerdown.stop @click='toggle'>
        <q-tooltip>{{ panel.hidden ? t('panel.show') : t('panel.hide') }}</q-tooltip>
    </q-btn>
</div>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
const { t } = useI18n();
import type { SidePanel } from '../scripts/settings';

/// The panel's size and visibility (a `settings.sidePanels` entry, bound with `v-model:panel`)
const panel = defineModel<SidePanel>('panel', { required: true });
const props = withDefaults(defineProps<{
    /// Which side of the handle the panel is on
    side: 'left' | 'right',
    min?: number,
    max?: number,
}>(), { min: 150, max: 600 });

const $1t = get1t();
const dragging = ref(false);

const icon = computed(() => (props.side == 'left') != panel.value.hidden ? 'mdi-chevron-left' : 'mdi-chevron-right');

/// Layouts that size to the window (Quick Tag tracklist) also listen for this
function changed() {
    window.dispatchEvent(new Event('panelresize'));
}

function toggle() {
    panel.value = { ...panel.value, hidden: !panel.value.hidden };
    changed();
    // Again after the drawer animation
    setTimeout(changed, 300);
    $1t.saveSettings(false);
}

function start(e: PointerEvent) {
    if (panel.value.hidden || e.button != 0) return;
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = panel.value.width;
    dragging.value = true;

    const move = (e: PointerEvent) => {
        const dx = (e.clientX - startX) * (props.side == 'left' ? 1 : -1);
        panel.value = { ...panel.value, width: Math.round(Math.min(props.max, Math.max(props.min, startWidth + dx))) };
        changed();
    };
    const up = () => {
        dragging.value = false;
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', up);
        window.removeEventListener('pointercancel', up);
        $1t.saveSettings(false);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
    window.addEventListener('pointercancel', up);
}
</script>

<style lang='scss'>
.panel-resizer {
    position: relative;
    flex: none;
    width: 8px;
    cursor: col-resize;
    z-index: 5;
    user-select: none;
    touch-action: none;

    &::after {
        content: '';
        position: absolute;
        top: 0;
        bottom: 0;
        left: 3px;
        width: 2px;
        background: transparent;
        transition: background 0.15s;
        pointer-events: none;
    }

    &:hover::after, &.panel-resizer-dragging::after {
        background: var(--q-primary);
    }
}

.panel-resizer-hidden {
    cursor: default;
    width: 14px;
    &::after { display: none; }
}

.panel-resizer-btn {
    position: absolute !important;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    z-index: 1;
    opacity: 0.55;
    transition: opacity 0.15s;
}

.panel-resizer:hover .panel-resizer-btn, .panel-resizer-hidden .panel-resizer-btn {
    opacity: 1;
}
</style>
