<!-- Grouped column filters (Tag screen) -->
<template>
<div v-if='showFilterBuilder' class='q-mx-md q-mb-sm q-pa-sm bg-dark rounded-borders qt-filter-builder' style='border: 1px solid rgba(255,255,255,0.12);'>
    <div class='row items-center justify-between q-mb-xs'>
        <div class='row items-center q-gutter-xs'>
            <span class='text-caption text-bold text-primary text-uppercase'>{{ t('qt.filter.title') }}</span>
            <q-btn-toggle
                v-if='filterGroups.length > 1'
                v-model='groupCombinator'
                dense
                no-caps
                unelevated
                size='xs'
                toggle-color='primary'
                toggle-text-color='black'
                color='grey-9'
                text-color='grey-4'
                :options='[{ label: t("qt.filter.matchAny"), value: "or" }, { label: t("qt.filter.matchAll"), value: "and" }]'
                @update:model-value='filterTracks()'
            />
        </div>
        <div class='row items-center q-gutter-xs'>
            <q-btn dense flat size='xs' color='primary' icon='mdi-plus' :label='t("qt.filter.addGroup")' @click='addFilterGroup()' />
            <q-btn v-if='filterGroups.length > 0' dense flat size='xs' color='grey-5' icon='mdi-close' :label='t("qt.filter.clear")' @click='clearFilterGroups()' />
        </div>
    </div>

    <div v-for='(group, gi) in filterGroups' :key='gi' class='q-pa-xs q-mb-xs bg-darker rounded-borders' style='border: 1px solid rgba(255,255,255,0.08);'>
        <div class='row items-center justify-between q-mb-xs q-px-xs'>
            <div class='row items-center q-gutter-xs'>
                <span class='text-caption text-grey-5'>{{ t('qt.filter.group', { n: gi + 1 }) }}</span>
                <q-btn-toggle
                    v-if='group.rules.length > 1'
                    v-model='group.match'
                    dense
                    no-caps
                    unelevated
                    size='xs'
                    toggle-color='primary'
                    toggle-text-color='black'
                    color='grey-9'
                    text-color='grey-4'
                    :options='[{ label: t("qt.filter.all"), value: "and" }, { label: t("qt.filter.any"), value: "or" }]'
                    @update:model-value='filterTracks()'
                />
            </div>
            <div class='row items-center q-gutter-xs'>
                <q-btn dense flat size='xs' color='primary' icon='mdi-plus' :label='t("qt.filter.rule")' @click='addFilterRule(gi)' />
                <q-btn dense flat round size='xs' color='red-4' icon='mdi-delete-outline' @click='removeFilterGroup(gi)' />
            </div>
        </div>

        <div v-for='(rule, ri) in group.rules' :key='ri' class='row items-center q-gutter-xs q-mb-xs q-px-xs no-wrap'>
            <q-select
                dense
                filled
                emit-value
                map-options
                v-model='rule.column'
                :options='filterColumnOptions'
                style='min-width: 150px;'
                @update:model-value='filterTracks()'
            />
            <q-select
                dense
                filled
                emit-value
                map-options
                v-model='rule.op'
                :options='FILTER_OPERATORS'
                style='min-width: 135px;'
                @update:model-value='filterTracks()'
            />
            <q-input
                v-if='rule.op !== "empty" && rule.op !== "not_empty"'
                dense
                filled
                v-model='rule.value'
                :placeholder='rule.op === "between" ? "min - max (e.g. 120 - 130)" : "Value..."'
                class='col'
                @update:model-value='filterTracks()'
            />
            <q-btn dense flat round size='xs' color='grey-5' icon='mdi-close' @click='removeFilterRule(gi, ri)' />
        </div>
    </div>
</div>
</template>

<script lang='ts' setup>
import { defaultFilterGroups } from '../../logic/columnFilter';
import { useQuickTagView } from './context';

const {
    t, FILTER_OPERATORS, showFilterBuilder, groupCombinator, filterGroups, filterColumnOptions,
    filterTracks,
} = useQuickTagView();

function addFilterGroup() {
    filterGroups.value.push({ match: 'and', rules: [{ column: 'title', op: 'contains', value: '' }] });
}

function removeFilterGroup(gi: number) {
    filterGroups.value.splice(gi, 1);
    filterTracks();
}

function addFilterRule(gi: number) {
    filterGroups.value[gi].rules.push({ column: 'title', op: 'contains', value: '' });
}

function removeFilterRule(gi: number, ri: number) {
    filterGroups.value[gi].rules.splice(ri, 1);
    if (filterGroups.value[gi].rules.length === 0) {
        filterGroups.value.splice(gi, 1);
    }
    filterTracks();
}

function clearFilterGroups() {
    filterGroups.value = defaultFilterGroups();
    filterTracks();
}
</script>
