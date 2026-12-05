<template>
<div class='row' style='width: 92%; margin-left: 6%'>
    <div class='text-subtitle2 text-primary text-bold' :class='[wide ? "col-3" : "col-2", first ? "q-mt-md" : "q-mt-lg"]'><slot name='title'>{{ title }}</slot></div>
    <div class='text-subtitle2 text-grey-4' :class='[wide ? "col-9" : "col-10", first ? "q-mt-md" : "q-mt-lg"]' style='line-height: 24px'><slot /></div>
</div>
</template>

<script lang='ts' setup>
// One topic of a help page: its name on the left, the text on the right. `first` sits closer to
// what is above it (the first topic of a page); `wide` gives the name a wider column
defineProps<{ title?: string; first?: boolean; wide?: boolean }>();
</script>
