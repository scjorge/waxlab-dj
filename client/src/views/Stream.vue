<template>
<div class='stream-page column no-wrap'>
    <!-- Platform sub tabs: a strip under the top bar, as the Tools sub tabs -->
    <q-tabs v-model='streamState.active' dense align='center' class='stream-tabs wl-text-2' active-color='primary' indicator-color='primary' no-caps>
        <q-tab v-for='platform in PLATFORMS' :key='platform.id' :name='platform.id' class='stream-tab'>
            <div class='row items-center no-wrap wl-gap-sm'>
                <q-icon :name='platform.icon' size='18px' :style='`color: ${platform.color}`'></q-icon>
                <span class='text-weight-bold'>{{platform.name}}</span>
                <span v-if='isUsable(streamState.platforms[platform.id].status)' class='stream-tab__dot' :aria-label='t("stream.connected")'></span>
            </div>
        </q-tab>
    </q-tabs>

    <q-tab-panels v-model='streamState.active' animated class='col bg-transparent stream-panels'>
        <q-tab-panel v-for='platform in PLATFORMS' :key='platform.id' :name='platform.id' class='q-pa-none'>
            <StreamPlatform :platform='platform.id'></StreamPlatform>
        </q-tab-panel>
    </q-tab-panels>
</div>
</template>

<script lang='ts' setup>
import { onMounted } from 'vue';
import StreamPlatform from '../components/StreamPlatform.vue';
import { useI18n } from '../scripts/i18n';
import { PLATFORMS, streamState, isUsable, streamSend, registerStreamEvents } from '../scripts/stream';

const { t } = useI18n();

registerStreamEvents();
onMounted(() => {
    streamSend('streamStatus');
    streamSend('streamDownloadedKeys');
});
</script>

<style scoped>
/* The window's height under the top bar: the platform's own columns scroll, not the page */
.stream-page { height: calc(100vh - var(--topbar-h)); min-height: 0; }
.stream-tabs { flex-shrink: 0; background: var(--bg-1); border-top: 1px solid var(--line); border-bottom: 1px solid var(--line); }
.stream-tab { padding: 0 var(--space-5); }
/* The "connected" dot next to a platform name */
.stream-tab__dot { width: 6px; height: 6px; border-radius: 50%; background: var(--accent); }
.stream-panels { min-height: 0; }
.stream-panels :deep(.q-panel),
.stream-panels :deep(.q-tab-panel) { height: 100%; }
</style>
