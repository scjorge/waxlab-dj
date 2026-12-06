<template>
<div class='stream-page'>
    <!-- Platform sub tabs -->
    <q-tabs v-model='streamState.active' dense align='center' class='text-grey-5 q-mb-sm' active-color='white' indicator-color='primary' no-caps>
        <q-tab v-for='platform in PLATFORMS' :key='platform.id' :name='platform.id' class='q-px-lg'>
            <div class='row items-center no-wrap'>
                <q-icon :name='platform.icon' size='sm' :style='`color: ${platform.color}`' class='q-mr-sm'></q-icon>
                <span class='text-weight-bold'>{{platform.name}}</span>
                <q-badge v-if='isUsable(streamState.platforms[platform.id].status)' rounded color='primary' class='q-ml-sm sv-dot'></q-badge>
            </div>
        </q-tab>
    </q-tabs>

    <q-tab-panels v-model='streamState.active' animated class='bg-transparent'>
        <q-tab-panel v-for='platform in PLATFORMS' :key='platform.id' :name='platform.id' class='q-pa-none'>
            <StreamPlatform :platform='platform.id'></StreamPlatform>
        </q-tab-panel>
    </q-tab-panels>
</div>
</template>

<script lang='ts' setup>
import { onMounted } from 'vue';
import StreamPlatform from '../components/StreamPlatform.vue';
import { PLATFORMS, streamState, isUsable, streamSend, registerStreamEvents } from '../scripts/stream';

registerStreamEvents();
onMounted(() => {
    streamSend('streamStatus');
    streamSend('streamDownloadedKeys');
});
</script>

<style lang='scss'>
.stream-page {
    padding: 8px 16px 0 16px;
}
</style>

<style scoped>
/* The "connected" dot next to a platform name */
.sv-dot { width: 8px; height: 8px; padding: 0; }
</style>
