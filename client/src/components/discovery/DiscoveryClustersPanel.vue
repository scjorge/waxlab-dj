<!-- Discovery sidebar, "clusters" mode -->
<template>
<div>
    <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.clustersTitle') }}</div>
    <div class="text-caption text-grey-5 q-mb-sm">{{ t('discovery.clustersHint') }}</div>

    <div class="row justify-between text-caption text-grey-4 q-mb-xs">
        <span>{{ t('discovery.clustersCount') }}</span>
        <span class="monospace">{{ state.clustersNum === 0 ? 'Auto' : state.clustersNum }}</span>
    </div>
    <q-slider v-model="state.clustersNum" :min="0" :max="12" :step="1" dense color="primary" class="q-mb-sm" />

    <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-sm" />

    <q-btn
        color="primary"
        text-color="black"
        icon="mdi-shape-outline"
        :label="t('discovery.runClusters')"
        class="full-width text-weight-bold"
        no-caps
        :loading="state.clustersLoading"
        @click="runClusters"
    />
</div>
</template>

<script lang="ts" setup>
import { useDiscovery } from './context';

const { state, t, runClusters } = useDiscovery();
</script>
