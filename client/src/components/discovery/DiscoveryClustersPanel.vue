<!-- Discovery sidebar, "clusters" mode (the Discover Clusters button is the panel's footer, in
     the view) -->
<template>
<div class="disc-panel">
    <WlSection :title="t('discovery.clustersTitle')">
        <div class="disc-hint">{{ t('discovery.clustersHint') }}</div>
        <WlSlider
            v-model="state.clustersNum"
            stacked :markers="false" :min="0" :max="12"
            :label="t('discovery.clustersCount')" :display="state.clustersNum === 0 ? 'Auto' : String(state.clustersNum)"
        />
        <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" />
    </WlSection>
</div>
</template>

<script lang="ts" setup>
import { WlSection, WlSlider } from '../ui';
import { useDiscovery } from './context';

const { state, t } = useDiscovery();
</script>
