<!-- A row's harmony dot and similarity badge (Playlists table and a playlist in the Tag list) -->
<template>
<span
    v-if='match.harmony'
    class='mm-dot'
    :class='match.harmony === "perfect" ? "bg-positive" : "bg-primary"'
>
    <q-tooltip>{{ match.harmony === 'perfect' ? t('playlists.matchPerfect') : t('playlists.matchKey') }}</q-tooltip>
</span>
<span
    v-if='match.similarity'
    class='mm-sim monospace'
    :class='match.similarity.tier === "high" ? "mm-sim--high" : "mm-sim--mid"'
>
    {{ Math.round(match.similarity.score) }}%
    <q-tooltip>{{ t('playlists.similarityBadgeTip', { sonic: Math.round(match.similarity.sonic), dj: Math.round(match.similarity.dj) }) }}</q-tooltip>
</span>
</template>

<script lang='ts'>
export interface TrackMatch {
    harmony: 'perfect' | 'key' | null;
    similarity: { score: number; sonic: number; dj: number; tier: 'high' | 'mid' } | null;
}
</script>

<script lang='ts' setup>
import { useI18n } from '../../scripts/i18n';

defineProps<{ match: TrackMatch }>();
const { t } = useI18n();
</script>

<style scoped>
.mm-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; }
.mm-sim {
    font-size: var(--fs-2xs); line-height: 1; padding: 2px 5px; border-radius: var(--radius-sm);
    font-weight: 700; flex-shrink: 0; color: var(--purple);
}
.mm-sim--high { background: rgba(186, 104, 200, 0.28); border: 1px solid rgba(186, 104, 200, 0.65); }
.mm-sim--mid { background: rgba(186, 104, 200, 0.14); border: 1px solid rgba(186, 104, 200, 0.35); }
</style>
