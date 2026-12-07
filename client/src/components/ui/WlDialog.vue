<!-- The frame of every dialog (ADR 001): one of the five widths, a
     header with the title and close button, a body that scrolls only vertically, and the actions.
     <WlDialog v-model='open' :title='title' size='md' :persistent='busy'>
         …body…
         <template #actions><q-btn … /></template>
     </WlDialog>
     Props: v-model, title, size ('sm' | 'md' | 'lg' | 'xl' | '2xl', default md), persistent,
     closable (default true; the close button hides while persistent), icon, iconColor (default
     primary), separator (the line
     under the header, default true).
     Slots: default (body), actions (footer, right-aligned), header-extra (beside the title),
     title (replaces the title text, for a header of another style: QtToolDialog).
     Other attributes and listeners (@show, @hide, @escape-key…) go to q-dialog; show() and hide()
     are exposed, so a Dialog plugin component can use it as its `dialogRef`. -->
<template>
<q-dialog ref='dialog' v-model='open' :persistent='persistent' v-bind='$attrs'>
    <q-card class='wl-dialog bg-dark text-white' :class='`wl-dialog--${size}`'>
        <q-card-section v-if='title || icon || $slots.title || $slots["header-extra"] || showClose' class='wl-dialog__header'>
            <q-icon v-if='icon' :name='icon' size='sm' :color='iconColor' />
            <div class='wl-dialog__title'>
                <slot name='title'><div class='wl-dialog__title-text text-weight-bold ellipsis'>{{ title }}</div></slot>
            </div>
            <slot name='header-extra' />
            <q-btn v-if='showClose' dense flat round icon='mdi-close' color='wl-2' v-close-popup data-test='wl-dialog-close' />
        </q-card-section>
        <q-separator v-if='separator' dark />
        <q-card-section class='wl-dialog__body'>
            <slot />
        </q-card-section>
        <q-card-actions v-if='$slots.actions' align='right' class='wl-dialog__actions'>
            <slot name='actions' />
        </q-card-actions>
    </q-card>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import type { QDialog } from 'quasar';

defineOptions({ inheritAttrs: false });

export type DialogSize = 'sm' | 'md' | 'lg' | 'xl' | '2xl';

const props = withDefaults(defineProps<{
    title?: string;
    size?: DialogSize;
    persistent?: boolean;
    closable?: boolean;
    icon?: string;
    iconColor?: string;
    separator?: boolean;
}>(), { title: '', size: 'md', persistent: false, closable: true, icon: undefined, iconColor: 'primary', separator: true });

const open = defineModel<boolean>({ default: false });
const dialog = ref<QDialog | null>(null);

const showClose = computed(() => props.closable && !props.persistent);

defineExpose({
    show: () => dialog.value?.show(),
    hide: () => dialog.value?.hide(),
});
</script>

<style scoped>
/* Quasar caps a dialog card at 560px (.q-dialog__inner--minimized > div): the size token decides */
.wl-dialog { display: flex; flex-direction: column; max-width: 92vw; border-radius: var(--radius-lg) !important; box-shadow: var(--shadow-2); }
.wl-dialog--sm { width: min(var(--dialog-sm), 92vw); }
.wl-dialog--md { width: min(var(--dialog-md), 92vw); }
.wl-dialog--lg { width: min(var(--dialog-lg), 92vw); }
.wl-dialog--xl { width: min(var(--dialog-xl), 92vw); }
.wl-dialog--2xl { width: min(var(--dialog-2xl), 92vw); }
.wl-dialog__header { display: flex; align-items: center; gap: var(--space-3); padding-bottom: var(--space-3); }
.wl-dialog__title { flex: 1 1 auto; min-width: 0; }
.wl-dialog__title-text { font-size: var(--fs-lg); }
/* Never sideways: whatever goes in the body is at most as wide as it */
.wl-dialog__body {
    display: flex; flex-direction: column; gap: var(--section-gap);
    flex: 1 1 auto; min-height: 0; max-height: var(--dialog-max-h);
    overflow-y: auto; overflow-x: hidden;
}
.wl-dialog__body > :deep(*) { min-width: 0; }
/* Quasar spaces the buttons itself (8px between q-btn-items) */
.wl-dialog__actions { padding: var(--space-3) var(--space-5) var(--space-5); }
</style>
