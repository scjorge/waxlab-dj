<!-- Track search box with suggestions, one per Discovery mode -->
<template>
    <q-input
        v-model="queries[mode]"
        dense
        outlined
        dark
        clearable
        :placeholder="placeholder"
        @update:model-value="(v) => onSearchInput(mode, v)"
        @keydown.esc.stop.prevent="clearSearch(mode)"
        @blur="clearSuggestions(mode)"
    >
        <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
    </q-input>

    <div v-if="suggestions[mode].length > 0" class="seed-suggestions q-mt-xs q-mb-sm rounded-borders">
        <div
            v-for="tr in suggestions[mode]"
            :key="mode + '-' + tr.trackId"
            class="row items-center no-wrap justify-between q-px-xs q-py-xs suggestion-row cursor-pointer"
            @mousedown.prevent="emit('pick', tr)"
        >
            <div class="col ellipsis text-caption text-grey-2" style="min-width: 0;">
                {{ tr.artist ? `${tr.artist} - ` : '' }}{{ tr.title || tr.filename }}
                <slot name="meta" :track="tr" />
            </div>
            <slot name="actions" :track="tr" />
        </div>
    </div>
</template>

<script lang="ts" setup>
import type { DiscoveryTrackSummary } from '../../scripts/discovery';
import { SearchMode, useDiscovery } from './context';

defineProps<{ mode: SearchMode; placeholder: string }>();
const emit = defineEmits<{ pick: [track: DiscoveryTrackSummary] }>();
const { queries, suggestions, onSearchInput, clearSearch, clearSuggestions } = useDiscovery();
</script>
