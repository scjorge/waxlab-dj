<!-- Discovery sidebar, "clusters" mode -->
<template>
<div>
    <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.clustersTitle') }}</div>
    <div class="text-caption wl-text-2 q-mb-sm">{{ t('discovery.clustersHint') }}</div>

    <div class="q-px-xs">
        <div class="row justify-between text-caption wl-text-1 q-mb-xs">
            <span>{{ t('discovery.clustersCount') }}</span>
            <span class="monospace">{{ state.clustersNum === 0 ? 'Auto' : state.clustersNum }}</span>
        </div>
        <q-slider v-model="state.clustersNum" :min="0" :max="12" :step="1" dense color="primary" class="q-mb-sm" />
    </div>

    <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-sm" />

    <div class="disc-actions">
        <q-btn
            color="primary"
            text-color="black"
            icon="mdi-shape-outline"
            :label="t('discovery.runClusters')"
            class="text-weight-bold"
            no-caps
            :loading="state.clustersLoading"
            @click="runClusters"
        />
    </div>
</div>
</template>

<script lang="ts" setup>
import { useDiscovery } from './context';

const { state, t, runClusters } = useDiscovery();
</script>
