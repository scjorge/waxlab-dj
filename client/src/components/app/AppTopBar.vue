<!-- The thin top bar (ADR 004): the search that opens the command palette (⌘K / Ctrl+K), the file
     transfers and Background tasks buttons, and Settings. -->
<template>
<div class='app-topbar'>
    <button type='button' class='app-topbar__search' data-test='palette-open' @click='emit("palette")'>
        <WlIcon name='mdi-magnify' size='sm' />
        <span class='app-topbar__hint ellipsis'>{{ t('palette.placeholder') }}</span>
        <span class='app-topbar__kbd'>{{ shortcut }}</span>
    </button>
    <div class='app-topbar__actions'>
        <q-btn
            v-if='ready'
            flat round dense
            :color='attentionJobs.length > 0 ? "amber-5" : activeJobs.length > 0 ? "primary" : "wl-1"'
            @click='transferState.drawerOpen = !transferState.drawerOpen'
        >
            <q-circular-progress
                v-if='activeJobs.length > 0'
                :value='Math.round(aggregateProgress * 100)'
                size='var(--icon-md)'
                :thickness='0.22'
                color='primary'
                track-color='raised'
            />
            <q-icon v-else name='mdi-swap-vertical' />
            <q-badge
                v-if='activeJobs.length > 0 || attentionJobs.length > 0'
                floating
                :color='attentionJobs.length > 0 ? "amber-8" : "primary"'
                :text-color='attentionJobs.length > 0 ? "white" : "black"'
                class='app-topbar__badge'
            >
                {{ activeJobs.length || attentionJobs.length }}
            </q-badge>
            <q-tooltip>{{ t('transfer.title') }}</q-tooltip>
        </q-btn>
        <ToolJobsButton v-if='ready' />
        <q-btn flat round dense color='wl-1' icon='mdi-cog-outline' data-test='open-settings' @click='emit("settings")'>
            <q-tooltip>{{ t('palette.settings') }}</q-tooltip>
        </q-btn>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { get1t } from '../../scripts/onetagger';
import { activeJobs, aggregateProgress, attentionJobs, transferState } from '../../scripts/transfers';
import ToolJobsButton from '../jobs/ToolJobsButton.vue';
import { WlIcon } from '../ui';

const emit = defineEmits<{ palette: []; settings: [] }>();
const $1t = get1t();
const { t } = useI18n();
const ready = computed(() => $1t.info.value.ready);
const shortcut = computed(() => ($1t.info.value.os === 'macos' ? '⌘K' : 'Ctrl K'));
</script>

<style scoped>
.app-topbar { display: flex; align-items: center; gap: var(--space-5); height: var(--topbar-h); padding: 0 var(--space-5); }
.app-topbar__search {
    display: flex; align-items: center; gap: var(--space-3); flex: 0 1 var(--dialog-md); min-width: 0;
    height: var(--control-h); padding: 0 var(--space-4); border: 1px solid var(--line); border-radius: var(--radius-pill);
    background: var(--bg-2); color: var(--text-3); font-size: var(--fs-base); cursor: pointer;
    transition: border-color var(--t-fast) var(--ease);
}
.app-topbar__search:hover { border-color: var(--line-strong); color: var(--text-2); }
.app-topbar__search:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
.app-topbar__hint { flex: 1 1 auto; min-width: 0; text-align: left; }
.app-topbar__kbd { flex-shrink: 0; padding: 0 var(--space-2); border: 1px solid var(--line-strong); border-radius: var(--space-2); font-size: var(--fs-2xs); }
.app-topbar__actions { display: flex; align-items: center; gap: var(--space-2); margin-left: auto; }
.app-topbar__badge { font-size: var(--fs-2xs); }
</style>
