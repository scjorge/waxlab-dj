<!-- The segmented toggle for a choice of 2–4 options: full width, equal segments, --control-h
     tall, labels on one line with an ellipsis. docs/refactor/layout/01-target.md §2.
     <WlSegmented v-model='mode' :options='[{ value: "off", label: "Off" }, …]' />
     Props: v-model, options ({ value, label, disable?, icon? }[]), dense (--control-h-sm).
     Other attributes (data-test, class) go to the q-btn-toggle it wraps. -->
<template>
<q-btn-toggle
    v-model='model'
    class='wl-segmented'
    :class='{ "wl-segmented--dense": dense }'
    :options='options'
    no-caps unelevated dense
    toggle-color='primary' toggle-text-color='black' color='grey-9'
/>
</template>

<script lang='ts' setup generic='T'>
export interface SegmentedOption<V> {
    value: V;
    label: string;
    disable?: boolean;
    icon?: string;
}

withDefaults(defineProps<{
    options: SegmentedOption<T>[];
    dense?: boolean;
}>(), { dense: false });

const model = defineModel<T>({ required: true });
</script>

<style scoped>
.wl-segmented {
    display: flex; width: 100%; min-width: 0;
    border: 1px solid rgba(255, 255, 255, 0.12); border-radius: var(--radius-sm); overflow: hidden;
}
.wl-segmented :deep(.q-btn) {
    flex: 1 1 0; min-width: 0; min-height: var(--control-h); padding: 0 var(--space-3); font-size: var(--fs-sm);
}
.wl-segmented--dense :deep(.q-btn) { min-height: var(--control-h-sm); font-size: var(--fs-xs); }
/* Quasar centres the label in a span: the ellipsis goes on that span, or the label is cut on
   both sides */
.wl-segmented :deep(.q-btn .q-btn__content) { flex-wrap: nowrap; min-width: 0; max-width: 100%; }
.wl-segmented :deep(.q-btn .q-btn__content > .block) {
    min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
</style>
