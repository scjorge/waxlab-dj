<!-- One playlist in "what the next sync changes" or its preview: the action as a coloured tag
     (New / Update / Remove / Same), the playlist and its track count. -->
<template>
<div class='ear'>
    <span class='ear__tag' :class='toneClass(ACTION_TONE[action])'>{{ t(`export.previewAction.${action}`) }}</span>
    <span class='ear__label ellipsis'>{{ label }}</span>
    <span class='ear__count wl-num'>{{ count }}</span>
</div>
</template>

<script lang='ts' setup>
import type { PreviewAction } from '../../generated/protocol';
import { ACTION_TONE } from '../../logic/export';
import { useI18n } from '../../scripts/i18n';
import { toneClass } from '../ui/tone';

defineProps<{ action: PreviewAction; label: string; count: string | number }>();
const { t } = useI18n();
</script>

<style scoped>
.ear {
    display: flex; align-items: center; gap: var(--space-4); min-width: 0;
    min-height: var(--control-h); padding: var(--space-2) 0; border-bottom: 1px solid var(--line);
}
.ear:last-child { border-bottom: 0; }
.ear__tag {
    flex-shrink: 0; padding: var(--space-1) var(--space-3); border-radius: var(--radius-sm);
    background: color-mix(in srgb, var(--tone) 16%, transparent); color: var(--tone);
    font-size: var(--fs-xs); font-weight: 600;
}
.ear__label { flex: 1 1 auto; min-width: 0; font-size: var(--fs-base); }
.ear__count { flex-shrink: 0; font-size: var(--fs-base); color: var(--text-2); }
</style>
