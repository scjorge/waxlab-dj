<!-- The destinations of the Export & Sync tab, each with its type and where it stands; Add offers
     the types this system supports (Apple Music only on macOS). -->
<template>
<div class='edl' data-test='export-list'>
    <div class='edl__head'>
        <span class='edl__title'>{{ t('export.destinations') }}</span>
        <q-btn outline dense no-caps size='sm' color='wl-2' icon='mdi-plus' :label='t("export.add")' data-test='export-add'>
            <q-menu dark auto-close>
                <q-list dense>
                    <q-item v-for='kind in state.kinds' :key='kind' clickable :data-test='`export-add-${kind}`' @click='addDestination(kind)'>
                        <q-item-section avatar><q-icon :name='KIND_ICON[kind]' /></q-item-section>
                        <q-item-section>
                            <q-item-label>{{ t(`export.kind.${kind}`) }}</q-item-label>
                            <q-item-label caption>{{ t(`export.kindHint.${kind}`) }}</q-item-label>
                        </q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-btn>
    </div>
    <q-scroll-area class='col'>
        <div v-if='state.loaded && state.destinations.length === 0' class='edl__empty'>
            {{ t('export.empty') }}
        </div>
        <div class='edl__items'>
            <button
                v-for='v in state.destinations'
                :key='v.destination.id'
                type='button'
                class='edl__item'
                :class='[toneClass(STATE_TONE[v.state]), { "edl__item--active": v.destination.id === state.selectedId, "edl__item--off": v.state === "unavailable" }]'
                data-test='export-item'
                @click='selectDestination(v.destination.id)'
            >
                <span class='edl__tile'><WlIcon :name='KIND_ICON[v.destination.kind]' size='md' /></span>
                <span class='edl__text'>
                    <span class='edl__name ellipsis'>{{ v.destination.name }}</span>
                    <WlProgress v-if='v.state === "running"' :value='null' />
                    <span class='edl__state ellipsis'>
                        <span class='edl__dot' />
                        {{ t(`export.state.${v.state}`) }}
                        <template v-if='v.state === "pending"'>· {{ v.changes.length }}</template>
                    </span>
                </span>
            </button>
        </div>
    </q-scroll-area>
</div>
</template>

<script lang='ts' setup>
import { KIND_ICON, STATE_TONE } from '../../logic/export';
import { useI18n } from '../../scripts/i18n';
import { addDestination, exportState as state, selectDestination } from '../../stores/export';
import { WlIcon, WlProgress } from '../ui';
import { toneClass } from '../ui/tone';

const { t } = useI18n();
</script>

<style scoped>
.edl { display: flex; flex-direction: column; min-height: 0; height: 100%; }
.edl__head { display: flex; align-items: center; justify-content: space-between; padding: var(--space-5) var(--space-5) var(--space-3); }
.edl__title { font-size: var(--fs-xs); font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-3); }
.edl__empty { padding: var(--space-5); font-size: var(--fs-sm); color: var(--text-3); }
.edl__items { display: flex; flex-direction: column; gap: var(--space-2); padding: var(--space-2) var(--space-4); }
.edl__item {
    display: flex; align-items: center; gap: var(--space-4); width: 100%; min-width: 0; padding: var(--space-3);
    border: 1px solid transparent; border-radius: var(--radius-md); background: transparent; color: var(--text-1);
    text-align: left; cursor: pointer; transition: background var(--t-fast) var(--ease), border-color var(--t-fast) var(--ease);
}
.edl__item:hover { background: var(--bg-hover); }
.edl__item:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.edl__item--active, .edl__item--active:hover { background: var(--bg-2); border-color: var(--line-strong); box-shadow: var(--shadow-1); }
.edl__item--off { opacity: 0.55; }
.edl__tile {
    display: grid; place-items: center; flex-shrink: 0; width: var(--control-h); height: var(--control-h);
    border-radius: var(--radius-sm); background: color-mix(in srgb, var(--tone) 16%, var(--bg-3)); color: var(--tone);
}
.edl__text { display: flex; flex-direction: column; gap: var(--space-1); flex: 1 1 auto; min-width: 0; }
.edl__name { font-size: var(--fs-base); font-weight: 600; }
.edl__state { display: flex; align-items: center; gap: var(--space-2); font-size: var(--fs-sm); color: var(--tone); }
.edl__dot { flex-shrink: 0; width: var(--space-3); height: var(--space-3); border-radius: 50%; background: var(--tone); }
</style>
