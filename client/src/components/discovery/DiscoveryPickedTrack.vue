<!-- A track chosen in a Discovery panel (journey A or B, the galaxy's reference): its badge, name
     and a button that clears it -->
<template>
<div class="disc-picked">
    <span class="disc-picked__badge" :class="`text-${tone}`">{{ badge }}</span>
    <span class="ellipsis col">{{ name }}</span>
    <q-btn flat round dense size="xs" icon="mdi-close" color="wl-2" @click="emit('clear')" />
</div>
</template>

<script lang="ts" setup>
import { computed } from 'vue';
import type { DiscoveryTrackSummary } from '../../scripts/discovery';

const props = defineProps<{ track: DiscoveryTrackSummary; badge: string; tone: string }>();
const emit = defineEmits<{ clear: [] }>();
const name = computed(() => `${props.track.artist ? `${props.track.artist} - ` : ''}${props.track.title || props.track.filename}`);
</script>

<style scoped>
/* A quiet row on the raised surface, as tall as a dense button */
.disc-picked {
    display: flex; align-items: center; gap: var(--space-3); min-width: 0; min-height: var(--control-h);
    padding: 0 var(--space-2) 0 var(--space-3); border-radius: var(--radius-sm); background: var(--bg-2);
    font-size: var(--fs-sm);
}
.disc-picked__badge { font-weight: 700; }
</style>
