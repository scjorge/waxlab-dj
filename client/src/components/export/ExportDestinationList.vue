<!-- The destinations of the Export & Sync tab, each with its type and where it stands; Add offers
     the types this system supports (Apple Music only on macOS). -->
<template>
<div class='edl column no-wrap' data-test='export-list'>
    <div class='row items-center justify-between q-pa-sm edl__head'>
        <span class='text-caption text-weight-bold text-grey-3 text-uppercase'>{{ t('export.destinations') }}</span>
        <q-btn outline dense no-caps size='sm' color='primary' icon='mdi-plus' :label='t("export.add")' data-test='export-add'>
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
        <div v-if='state.loaded && state.destinations.length === 0' class='text-caption text-grey-5 q-pa-md'>
            {{ t('export.empty') }}
        </div>
        <div class='q-pa-sm wl-stack-xs'>
            <div
                v-for='v in state.destinations'
                :key='v.destination.id'
                class='edl__item row no-wrap items-center wl-gap-sm q-px-sm q-py-xs rounded-borders cursor-pointer'
                :class='{ "edl__item--active": v.destination.id === state.selectedId }'
                data-test='export-item'
                @click='selectDestination(v.destination.id)'
            >
                <q-icon :name='KIND_ICON[v.destination.kind]' size='20px' color='grey-3' />
                <div class='edl__text column'>
                    <span class='text-body2 text-grey-1 ellipsis'>{{ v.destination.name }}</span>
                    <span class='text-caption ellipsis' :class='`text-${STATE_LOOK[v.state].color}`'>
                        <q-icon :name='STATE_LOOK[v.state].icon' :class='{ "edl__spin": v.state === "running" }' />
                        {{ t(`export.state.${v.state}`) }}
                        <template v-if='v.state === "pending"'>· {{ v.changes.length }}</template>
                    </span>
                </div>
            </div>
        </div>
    </q-scroll-area>
</div>
</template>

<script lang='ts' setup>
import { KIND_ICON, STATE_LOOK } from '../../logic/export';
import { useI18n } from '../../scripts/i18n';
import { addDestination, exportState as state, selectDestination } from '../../stores/export';

const { t } = useI18n();
</script>

<style scoped>
.edl { min-height: 0; height: 100%; }
.edl__head { border-bottom: 1px solid rgba(255, 255, 255, 0.06); }
.edl__item:hover { background: rgba(255, 255, 255, 0.04); }
.edl__item--active { background: rgba(255, 255, 255, 0.08); }
.edl__text { min-width: 0; flex: 1 1 auto; }
.edl__spin { animation: edl-spin 1.2s linear infinite; }
@keyframes edl-spin { to { transform: rotate(360deg); } }
</style>
