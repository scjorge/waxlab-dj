<!-- "Pick Tracks…" and "Use playing track", side by side and as wide as the panel (one alone takes
     the whole row). One per Discovery mode that takes tracks. -->
<template>
<div class="disc-pick-buttons">
    <q-btn
        outline no-caps color="wl-2" icon="mdi-music-box-multiple-outline"
        :label="t('discovery.selectTracksBtn')"
        @click="openTrackPicker(mode)"
    />
    <q-btn
        v-if="$1t.player.value.path"
        outline no-caps color="wl-2" icon="mdi-play-box-outline"
        :label="t('discovery.useCurrentPlayer')"
        @click="useCurrentPlayerTrack(mode)"
    />
</div>
</template>

<script lang="ts" setup>
import { useDiscovery, type SearchMode } from './context';

defineProps<{ mode: SearchMode }>();
const { $1t, t, openTrackPicker, useCurrentPlayerTrack } = useDiscovery();
</script>

<style scoped>
/* Equal columns that wrap to one when the panel is too narrow for two labels */
.disc-pick-buttons { display: grid; grid-template-columns: repeat(auto-fit, minmax(110px, 1fr)); gap: var(--form-gap); }
.disc-pick-buttons .q-btn { min-height: var(--control-h); min-width: 0; font-size: var(--fs-sm); color: var(--text-1) !important; }
/* The outline in the fields' quiet line, the icon at the text's size */
.disc-pick-buttons .q-btn::before { border-color: var(--line-strong); }
.disc-pick-buttons :deep(.q-icon) { font-size: var(--fs-lg); }
.disc-pick-buttons :deep(.q-btn__content) { flex-wrap: nowrap; }
.disc-pick-buttons :deep(.block) { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
