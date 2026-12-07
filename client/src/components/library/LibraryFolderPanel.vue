<!-- The Collection's side panel, in the look of Export & Sync's list: the library folders (each with
     its track and analysed counts and, on hover, Open in Tag / Explorer / Analyze / Remove) and the
     ignored folders. Add opens the folder picker: emits pick ('root' | 'exclude'). -->
<template>
<div class='lfp' data-test='library-folders'>
    <div class='lfp__head'>
        <span class='lfp__title'>{{ t('library.rootsTitle') }}</span>
        <q-btn outline dense no-caps size='sm' color='wl-2' icon='mdi-plus' :label='t("library.addFolder")' @click='emit("pick", "root")' />
    </div>
    <!-- The content as wide as the panel (never wider: long names ellipsize, the buttons stay in) -->
    <q-scroll-area class='col lfp__scroll' :content-style='FIT' :content-active-style='FIT'>
        <div v-if='roots.length === 0' class='lfp__empty'>{{ t('library.emptyRoots') }}</div>
        <div class='lfp__items'>
            <div v-for='r in roots' :key='r' class='lfp__item' data-test='lib-root'>
                <span class='lfp__tile'><WlIcon name='mdi-folder-music' size='md' /></span>
                <span class='lfp__text'>
                    <span class='lfp__name ellipsis'>{{ folderLabel(r) }}</span>
                    <span class='lfp__count ellipsis wl-num'>
                        {{ stats[r]?.total ?? 0 }} {{ t('library.tracksCount') }}
                        <template v-if='(stats[r]?.total ?? 0) > 0'> · {{ stats[r]?.analyzed ?? 0 }} {{ t('library.analyzedCount') }}</template>
                    </span>
                    <q-tooltip>{{ r }}</q-tooltip>
                </span>
                <span class='lfp__actions'>
                    <q-btn
                        v-for='a in actions' :key='a.icon'
                        flat round dense size='sm' :icon='a.icon' :color='a.color'
                        :data-test='a.test' @click.stop='a.run(r)'
                    >
                        <q-tooltip>{{ t(a.label) }}</q-tooltip>
                    </q-btn>
                </span>
            </div>
        </div>

        <div class='lfp__head lfp__head--sub'>
            <span class='lfp__title'>{{ t('library.excludedTitle') }}</span>
            <q-btn flat dense no-caps size='sm' color='wl-2' icon='mdi-folder-remove-outline' :label='t("library.addExcluded")' @click='emit("pick", "exclude")' />
        </div>
        <div v-if='excluded.length === 0' class='lfp__empty'>{{ t('library.noExcluded') }}</div>
        <div class='lfp__items'>
            <div v-for='ex in excluded' :key='ex' class='lfp__item lfp__item--off'>
                <span class='lfp__tile lfp__tile--off'><WlIcon name='mdi-folder-off-outline' size='sm' /></span>
                <span class='lfp__text'>
                    <span class='lfp__name ellipsis'>{{ folderLabel(ex) }}</span>
                    <q-tooltip>{{ ex }}</q-tooltip>
                </span>
                <span class='lfp__actions'>
                    <q-btn flat round dense size='sm' icon='mdi-close' color='wl-2' @click='removeLibraryExclusion(ex)'>
                        <q-tooltip>{{ t('library.removeExcluded') }}</q-tooltip>
                    </q-btn>
                </span>
            </div>
        </div>
    </q-scroll-area>
</div>
</template>

<script lang='ts' setup>
import { useRouter } from 'vue-router';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { explorerState } from '../../scripts/explorer';
import { removeLibraryExclusion, removeLibraryRoot } from '../../scripts/library';
import { WlIcon } from '../ui';

defineProps<{
    roots: readonly string[];
    excluded: readonly string[];
    /** Tracks and analysed tracks under each root */
    stats: Record<string, { total: number; analyzed: number }>;
}>();
const emit = defineEmits<{ pick: ['root' | 'exclude'] }>();
const FIT = { width: '100%', minWidth: '0' };
const $1t = get1t();
const router = useRouter();
const { t } = useI18n();

function folderLabel(p: string): string {
    const parts = p.replace(/[/\\]+$/, '').split(/[/\\]/);
    return parts[parts.length - 1] || p;
}

/** What each folder offers, as data: one button each */
const actions: { icon: string; color: string; label: string; test: string; run: (dir: string) => void }[] = [
    { icon: 'mdi-tag-multiple', color: 'primary', label: 'library.openInTag', test: 'lib-root-tag', run: (dir) => {
        $1t.settings.value.path = dir;
        $1t.loadQuickTag();
        router.push('/tag');
    } },
    { icon: 'mdi-folder-open-outline', color: 'wl-1', label: 'library.openInExplorer', test: 'lib-root-explorer', run: (dir) => {
        $1t.explorer.openInActiveTab(explorerState.value.activePaneId || 'left', dir);
        router.push('/explorer');
    } },
    { icon: 'mdi-waveform', color: 'amber-4', label: 'library.analyzeFolder', test: 'lib-root-analyze', run: (dir) => {
        $1t.settings.value.analyzer.path = dir;
        router.push({ path: '/analyzer', query: { tab: 'run' } });
    } },
    { icon: 'mdi-close', color: 'wl-2', label: 'library.removeRoot', test: 'lib-root-remove', run: removeLibraryRoot },
];
</script>

<style scoped>
.lfp { display: flex; flex-direction: column; min-height: 0; height: 100%; }
.lfp__scroll :deep(.q-scrollarea__content) { max-width: 100%; }
.lfp__head { display: flex; align-items: center; justify-content: space-between; gap: var(--space-3); padding: var(--space-5) var(--space-5) var(--space-3); }
.lfp__head--sub { padding-top: var(--space-6); }
.lfp__title { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-3); }
.lfp__empty { padding: 0 var(--space-5); font-size: var(--fs-sm); color: var(--text-3); }
.lfp__items { display: flex; flex-direction: column; gap: var(--space-2); padding: var(--space-2) var(--space-4); }
.lfp__item {
    position: relative; display: flex; align-items: center; gap: var(--space-4); min-width: 0; padding: var(--space-3);
    border: 1px solid transparent; border-radius: var(--radius-md); color: var(--text-1);
    transition: background var(--t-fast) var(--ease);
}
.lfp__item:hover { background: var(--bg-hover); }
.lfp__item--off { padding: var(--space-2) var(--space-3); color: var(--text-2); }
.lfp__tile {
    display: grid; place-items: center; flex-shrink: 0; width: var(--control-h); height: var(--control-h);
    border-radius: var(--radius-sm); background: color-mix(in srgb, var(--accent) 16%, var(--bg-3)); color: var(--accent);
}
.lfp__tile--off { width: var(--control-h-sm); height: var(--control-h-sm); background: color-mix(in srgb, var(--warn) 14%, var(--bg-3)); color: var(--warn); }
.lfp__text { display: flex; flex-direction: column; gap: var(--space-1); flex: 1 1 auto; min-width: 0; }
.lfp__name { font-size: var(--fs-base); font-weight: 600; }
.lfp__count { font-size: var(--fs-sm); color: var(--text-2); }
/* The folder's buttons show on hover (and keyboard focus), over the end of its text */
.lfp__actions {
    position: absolute; right: var(--space-2); top: 50%; transform: translateY(-50%);
    display: flex; align-items: center; padding-left: var(--space-3);
    background: linear-gradient(90deg, transparent, var(--bg-1) var(--space-3));
    opacity: 0; transition: opacity var(--t-fast) var(--ease);
}
.lfp__item:hover .lfp__actions, .lfp__actions:focus-within { opacity: 1; }
</style>
