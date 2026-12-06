<template>
    <WlDialog v-model="dlg.open" size="lg" :title="`${t('playlists.smartRulesTitle')} — ${dlg.name}`" :closable="false"
        icon="mdi-auto-fix" icon-color="amber-5">
        <template #header-extra>
            <q-select
                v-model="dlg.matchMode"
                :options="[{ label: t('playlists.matchAll'), value: 'all' }, { label: t('playlists.matchAny'), value: 'any' }]"
                emit-value map-options dense outlined class="sr-match"
            />
        </template>

        <div class="sr-rules">
            <div v-for="(rule, i) in dlg.rules" :key="i" class="sr-rule">
                <q-select v-model="rule.field" :options="smartFieldOptions" emit-value map-options dense outlined />
                <q-select v-model="rule.op" :options="opsForField(rule.field)" emit-value map-options dense outlined />
                <q-input
                    v-if="!['is_empty', 'is_not_empty', 'is_true', 'is_false'].includes(rule.op) && rule.field !== 'analyzed'"
                    v-model="rule.value" dense outlined
                    :class="{ 'sr-value-wide': rule.op !== 'between' }"
                    :placeholder="rule.op === 'between' ? t('common.min') : t('playlists.value')"
                />
                <q-input v-if="rule.op === 'between'" v-model="rule.value2" dense outlined :placeholder="t('common.max')" />
                <q-btn flat round dense icon="mdi-delete-outline" color="negative" class="sr-delete" @click="dlg.rules.splice(i, 1)" />
            </div>
            <q-btn flat dense no-caps icon="mdi-plus" color="primary" class="self-start" :label="t('playlists.addRule')" @click="addRule" />
        </div>
        <q-separator />

        <div class="sr-sort">
            <q-select v-model="dlg.sort" :options="smartSortOptions" emit-value map-options dense outlined :label="t('playlists.sortBy')" />
            <q-input v-model.number="dlg.limit" type="number" dense outlined :label="t('playlists.limitLabel')" />
        </div>

        <template #actions>
            <q-btn flat no-caps :label="t('common.cancel')" v-close-popup />
            <q-btn color="primary" text-color="black" no-caps :label="t('common.save')" @click="save" />
        </template>
    </WlDialog>
</template>

<script lang="ts" setup>
// Rules, sort and limit of a smart playlist (6.3, from PlaylistTreePanel)
import { computed, ref } from 'vue';
import { WlDialog } from '../ui';
import { get1t } from '../../scripts/onetagger';
import { useI18n, fieldLabel, opLabel } from '../../scripts/i18n';
import { PlaylistNode, SmartRule, SmartRulesConfig } from '../../scripts/playlists';

const $1t = get1t();
const { t } = useI18n();

const dlg = ref<{
    open: boolean;
    nodeId: string | null;
    name: string;
    parentId: string | null;
    matchMode: 'all' | 'any';
    rules: SmartRule[];
    sort: string;
    limit: number | null;
}>({ open: false, nodeId: null, name: '', parentId: null, matchMode: 'all', rules: [], sort: 'bpm_asc', limit: null });

const smartFieldOptions = computed(() => [
    ...['bpm', 'key', 'genre', 'artist', 'title', 'energy', 'year'].map(value => ({ label: fieldLabel(value), value })),
    { label: fieldLabel('durationSec'), value: 'duration' },
    { label: fieldLabel('analyzed'), value: 'analyzed' },
]);

const smartSortOptions = computed(() => [
    { label: 'BPM ↑', value: 'bpm_asc' },
    { label: 'BPM ↓', value: 'bpm_desc' },
    { label: `${fieldLabel('key')} ↑`, value: 'key_asc' },
    { label: `${fieldLabel('energy')} ↓`, value: 'energy_desc' },
    { label: t('pl.sort.az', { field: fieldLabel('artist') }), value: 'artist_asc' },
    { label: t('pl.sort.az', { field: fieldLabel('title') }), value: 'title_asc' },
    { label: `${fieldLabel('duration')} ↑`, value: 'duration_asc' },
    { label: t('pl.sort.updated'), value: 'updated_desc' },
]);

function opsForField(field: string) {
    if (['bpm', 'year', 'duration', 'energy'].includes(field)) {
        return [
            { label: opLabel('between'), value: 'between' },
            { label: '>=', value: 'gte' },
            { label: '<=', value: 'lte' },
            { label: '>', value: 'gt' },
            { label: '<', value: 'lt' },
            { label: '=', value: 'equals' },
        ];
    }
    if (field === 'analyzed') {
        return [{ label: t('common.yes'), value: 'is_true' }, { label: t('common.no'), value: 'is_false' }];
    }
    return [
        ...['contains', 'not_contains', 'equals', 'starts_with', 'is_empty', 'is_not_empty'].map(value => ({ label: opLabel(value), value })),
    ];
}

/** A new smart playlist, starting from a BPM range */
function openNew(name: string, parentId: string | null) {
    dlg.value = {
        open: true, nodeId: null, name, parentId, matchMode: 'all',
        rules: [{ field: 'bpm', op: 'between', value: '118', value2: '126' }],
        sort: 'bpm_asc', limit: 100,
    };
}

function openFor(node: PlaylistNode) {
    let parsed: SmartRulesConfig = { matchMode: 'all', rules: [] };
    try { if (node.smartRulesJson) parsed = JSON.parse(node.smartRulesJson); } catch { /* invalid rules: start empty */ }
    dlg.value = {
        open: true, nodeId: node.nodeId, name: node.name, parentId: node.parentId || null,
        matchMode: parsed.matchMode || 'all', rules: (parsed.rules || []).map(r => ({ ...r })),
        sort: node.smartSort || 'bpm_asc', limit: node.smartLimit ?? null,
    };
}

function addRule() {
    dlg.value.rules.push({ field: 'genre', op: 'contains', value: '', value2: '' });
}

function save() {
    const rulesJson = JSON.stringify({ matchMode: dlg.value.matchMode, rules: dlg.value.rules });
    const limit = dlg.value.limit && dlg.value.limit > 0 ? dlg.value.limit : null;
    if (dlg.value.nodeId) {
        $1t.playlists.updateNode({ nodeId: dlg.value.nodeId, smartRulesJson: rulesJson, smartSort: dlg.value.sort, smartLimit: limit });
    } else {
        $1t.playlists.createNode({
            kind: 'smart', parentId: dlg.value.parentId, name: dlg.value.name,
            smartRulesJson: rulesJson, smartSort: dlg.value.sort, smartLimit: limit,
        });
    }
    dlg.value.open = false;
}

defineExpose({ openNew, openFor });
</script>

<style scoped>
/* Field and operator columns keep the widths the rules had (140 / 150 px), the value takes the rest;
   "between" splits it in min and max (110 px) */
.sr-match { width: 180px; }
.sr-rules { display: flex; flex-direction: column; gap: var(--form-gap); }
.sr-rule { display: grid; grid-template-columns: 140px 150px minmax(0, 1fr) 110px auto; gap: var(--space-2); align-items: center; }
.sr-rule > * { min-width: 0; }
.sr-value-wide { grid-column: 3 / 5; }
.sr-delete { grid-column: 5; }
.sr-sort { display: grid; grid-template-columns: minmax(0, 1fr) 140px; gap: var(--form-gap); }
</style>
