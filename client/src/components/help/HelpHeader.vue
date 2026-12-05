<template>
<!-- The top of a help page: the screen's title and which page this is -->
<div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ title }}</div>
<div class='q-mt-xs text-center'>
    <q-badge color='primary'>
        <span class='text-number text-bold text-black'>{{ page + 1 }} / {{ pages }}</span>
    </q-badge>
</div>
</template>

<script lang='ts' setup>
defineProps<{ title: string; page: number; pages: number }>();
</script>
