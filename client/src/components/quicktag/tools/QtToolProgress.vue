<template>
<!-- The progress box of a QuickTag tool dialog: what it is doing, how far, and the bar; the slot
     goes under the bar -->
<div class='q-pa-sm bg-darker rounded-borders'>
    <div class='row items-center justify-between text-caption q-mb-xs'>
        <span class='text-grey-4'>{{ label }}</span>
        <span class='monospace text-primary'>{{ count }}</span>
    </div>
    <q-linear-progress :indeterminate='indeterminate' :value='value' color='primary' />
    <slot />
</div>
</template>

<script lang='ts' setup>
defineProps<{
    label: string;
    /** "3 / 10", "40%", "..." */
    count: string | number;
    /** 0 to 1 */
    value: number;
    indeterminate?: boolean;
}>();
</script>
