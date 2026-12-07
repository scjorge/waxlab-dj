<!-- The harmony and similarity highlight buttons of a playlist (the Playlists toolbar, and a playlist
     loaded in the Tag list); the state is a useMatchHighlights instance -->
<template>
<div class="row items-center no-wrap mhc">
    <q-btn
        flat dense no-caps size="sm"
        :color="highlightHarmony ? 'primary' : 'wl-2'"
        icon="mdi-music-clef-treble"
        :label="t('playlists.harmony')"
        @click="toggleHighlightHarmony"
    >
        <q-tooltip>{{ t('playlists.harmonyTip') }}</q-tooltip>
    </q-btn>

    <div class="row items-center no-wrap pl-sim-group">
        <q-btn
            flat dense no-caps size="sm"
            :color="highlightSimilarity ? 'purple-4' : 'wl-2'"
            icon="mdi-waveform"
            :label="t('playlists.similarity')"
            @click="toggleHighlightSimilarity"
        >
            <q-tooltip>{{ t('playlists.similarityTip') }}</q-tooltip>
        </q-btn>

        <template v-if="highlightSimilarity">
            <q-btn
                outline dense no-caps size="sm"
                color="purple-3"
                class="pl-sim-pct-btn monospace"
            >
                <span class="row items-center no-wrap" style="gap: var(--space-2);">
                    <span>≥ {{ similarityMinPct }}%</span>
                    <q-spinner-dots v-if="simLoading" size="12px" color="purple-3" />
                    <q-icon
                        v-else-if="$1t.player.value.path && simSourceAnalyzed === false"
                        name="mdi-alert-circle-outline"
                        size="13px"
                        color="amber-5"
                    />
                </span>
                <q-tooltip v-if="$1t.player.value.path && simSourceAnalyzed === false">
                    {{ t('playlists.similarityNotAnalyzed') }}
                </q-tooltip>
                <q-menu dark class="bg-dark wl-text-1 pl-sim-menu">
                    <div class="q-pa-md wl-menu-lg">
                        <div class="row items-center justify-between q-mb-xs">
                            <span class="text-caption wl-text-1">{{ t('playlists.similarityMin') }}</span>
                            <span class="text-subtitle2 text-bold text-purple-3 monospace">{{ similarityMinPct }}%</span>
                        </div>
                        <q-slider
                            v-model="similarityMinPct"
                            :min="50"
                            :max="98"
                            :step="1"
                            color="purple-4"
                            @update:model-value="saveSimilarityPrefs"
                        />
                        <div class="row items-center justify-between wl-gap-x-xs q-mt-xs q-mb-sm">
                            <q-btn
                                v-for="preset in [70, 75, 80, 85, 90]"
                                :key="preset"
                                dense no-caps size="xs"
                                :unelevated="similarityMinPct === preset"
                                :flat="similarityMinPct !== preset"
                                :color="similarityMinPct === preset ? 'purple-4' : 'wl-2'"
                                :text-color="similarityMinPct === preset ? 'black' : undefined"
                                class="monospace"
                                :label="`${preset}%`"
                                @click="setSimilarityPreset(preset)"
                            />
                        </div>
                        <q-separator color="raised" class="q-my-sm" />
                        <div class="row items-center justify-between q-mb-xs">
                            <span class="text-caption wl-text-1">{{ t('playlists.similarityMode') }}</span>
                            <WlSegmented
                                inline dense
                                v-model="similarityMode"
                                toggle-color="purple-4"
                                :options="[
                                    { label: t('playlists.similarityModeSonic'), value: 'sonic' },
                                    { label: t('playlists.similarityModeDj'), value: 'dj' },
                                ]"
                                @update:model-value="saveSimilarityPrefs"
                            />
                        </div>
                        <div class="text-caption wl-text-2" style="font-size: var(--fs-xs);">
                            {{ similarityMode === 'dj' ? t('playlists.similarityModeDjHint') : t('playlists.similarityModeSonicHint') }}
                        </div>
                        <q-separator color="raised" class="q-my-sm" />
                        <div class="text-caption">
                            <span v-if="!$1t.player.value.path" class="wl-text-2">
                                {{ t('playlists.similarityNoTrack') }}
                            </span>
                            <span v-else-if="simSourceAnalyzed === false" class="text-amber-5">
                                {{ t('playlists.similarityNotAnalyzed') }}
                            </span>
                            <span v-else class="text-purple-3">
                                {{ t('playlists.similarityMatches', { count: matchCount }) }}
                            </span>
                        </div>
                    </div>
                </q-menu>
            </q-btn>

            <q-btn
                v-if="sortable"
                flat round dense size="sm"
                :icon="sortActive && sortDir === 'asc' ? 'mdi-sort-ascending' : 'mdi-sort-descending'"
                :color="sortActive ? 'purple-4' : 'wl-2'"
                @click="emit('sort')"
            >
                <q-tooltip>{{ t('playlists.similaritySortTip') }}</q-tooltip>
            </q-btn>
        </template>
    </div>
</div>
</template>

<script lang="ts" setup>
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import type { MatchHighlights } from '../../composables/useMatchHighlights';
import { WlSegmented } from '../ui';

const props = defineProps<{
    hl: MatchHighlights;
    /** Tracks above the similarity threshold */
    matchCount: number;
    /** Shows the sort-by-similarity button */
    sortable?: boolean;
    sortActive?: boolean;
    sortDir?: 'asc' | 'desc';
}>();
const emit = defineEmits<{ (e: 'sort'): void }>();
const $1t = get1t();
const { t } = useI18n();
// The instance does not change while the component lives: its refs are used as they are
const {
    highlightHarmony, highlightSimilarity, similarityMinPct, similarityMode, simLoading, simSourceAnalyzed,
    toggleHighlightHarmony, saveSimilarityPrefs, setSimilarityPreset, toggleHighlightSimilarity,
} = props.hl;
</script>

<style scoped src='./PlaylistToolbar.css'></style>
<style scoped>
.mhc { gap: var(--space-3); }
</style>
