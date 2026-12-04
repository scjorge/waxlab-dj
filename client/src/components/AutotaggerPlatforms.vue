<template>
    <div class='row justify-center' :class='{"q-pb-xl q-mb-xl": !dense}'>
        <draggable v-model='$1t.info.value.platforms' @update='syncPlatforms' @end='syncPlatforms' :force-fallback='true' :item-key='(p: any) => p.platform.id'>
            <template #item='{ element: platform, index }'>
                <q-card flat class='card q-ma-md'>
                    <q-card-section horizontal class='row justify-between items-center'>
                        <q-card-section class='col'>
                            <div class='row'>
                                <q-checkbox :model-value='isEnabled(platform.platform.id)' class='cb' @update:model-value='update(platform.platform.id)'></q-checkbox>
                                <div class='text-h6 q-mt-xs'>
                                    {{platform.platform.name}}
                                    
                                    <!-- Speed icon -->
                                    <span>
                                        <span class='q-pl-xs text-grey-7'>
                                            <q-icon v-if='platform.platform.maxThreads == 1' name='mdi-speedometer-slow' size='xs' class='q-pb-xs'></q-icon>
                                            <q-icon v-if='platform.platform.maxThreads > 1' name='mdi-speedometer-medium' size='xs' class='q-pb-xs'></q-icon>
                                            <q-icon v-if='platform.platform.maxThreads == 0' name='mdi-speedometer' size='xs' class='q-pb-xs'></q-icon>
                                        </span>
                                        <q-tooltip>
                                            <span v-if='platform.platform.maxThreads'>{{ t('at.maxThreadsTip', { n: platform.platform.maxThreads }) }}</span>
                                            <span v-else>{{ t('at.unlimitedThreadsTip') }}</span>
                                        </q-tooltip>
                                    </span>

                                    <!-- Auth info -->
                                    <span v-if='platform.platform.requiresAuth'>
                                        <span class='q-pl-xs text-grey-8'>
                                            <q-icon name='mdi-lock' size='xs' class='q-pb-xs'></q-icon>
                                        </span>
                                        <q-tooltip>
                                            <span>{{ t('at.requiresAccount') }}</span>
                                        </q-tooltip>
                                    </span>

                                    <!-- Lyrics icon -->
                                    <span v-if='hasLyrics(platform)'>
                                        <span class='q-pl-xs text-grey-8'>
                                            <q-icon name='mdi-microphone' size='xs' class='q-pb-xs'></q-icon>
                                        </span>
                                        <q-tooltip>
                                            <span>{{ t('at.canFetchLyrics') }}</span>
                                        </q-tooltip>
                                    </span>
    
                                </div>
                            </div>
                            <div v-if='!dense' class='text-subtitle2 q-ml-sm text-left text-grey-6'>
                                <span v-html='platformDesc(platform.platform)'></span>
                            </div>
                            <div v-if='!platform.builtIn' class='text-grey-8 q-pl-sm text-bold monospace text-left' style='font-size: var(--fs-2xs);'>
                                [{{platform.platform.id}}@{{platform.platform.version}}]
                            </div>
                        </q-card-section>
                        <q-card-section class='row items-center no-wrap q-pr-sm'>
                            <img draggable='false' class='q-pa-xs' :class='{"q-mt-sm": !dense}' :src='platform.icon' :height='dense ? 40 : 50'>
                            <div class='column q-ml-xs'>
                                <q-btn flat dense round size='xs' icon='mdi-chevron-up' color='grey-5' :disable='index == 0' @click.stop='movePlatform(index, -1)'></q-btn>
                                <q-btn flat dense round size='xs' icon='mdi-chevron-down' color='grey-5' :disable='index == $1t.info.value.platforms.length - 1' @click.stop='movePlatform(index, 1)'></q-btn>
                            </div>
                        </q-card-section>
                    </q-card-section>
                </q-card>
            </template>
        </draggable>        
    </div>

</template>

<script lang='ts' setup>
import { onMounted } from 'vue';
import { get1t } from '../scripts/onetagger.js';
import draggable from 'vuedraggable';
import { AutotaggerPlatform, SupportedTag } from '../scripts/autotagger';
import { useI18n } from '../scripts/i18n';


const { dense } = defineProps({
    dense: { type: Boolean, default: false }
});
const $1t = get1t();
const { t } = useI18n();

// Update config
function update(platform: string) {
    let i = $1t.config.value.platforms.indexOf(platform);
    if (i == -1)
        $1t.config.value.platforms.push(platform);
    else
        $1t.config.value.platforms.splice(i, 1);
    syncPlatforms();
}

// Is platform enabled
function isEnabled(platform: string) {
    return $1t.config.value.platforms.includes(platform);
}

// Sync platforms order to config
function syncPlatforms() {
    $1t.config.value.platforms = $1t.info.value.platforms.map((p) => p.platform.id).filter((p) => $1t.config.value.platforms.includes(p));
}

// Move platform up or down in priority order
function movePlatform(index: number, delta: number) {
    const list = $1t.info.value.platforms;
    const target = index + delta;
    if (target < 0 || target >= list.length) return;
    const [item] = list.splice(index, 1);
    list.splice(target, 0, item);
    syncPlatforms();
}

/// Does the platform have lyrics
function hasLyrics(platform: AutotaggerPlatform) {
    return platform.supportedTags.includes(SupportedTag.UnsyncedLyrics) || platform.supportedTags.includes(SupportedTag.SyncedLyrics);
}

function platformDesc(info: { id: string, description: string }) {
    const key = `at.platformDesc.${info.id}`;
    const res = t(key);
    return res === key ? info.description : res;
}

onMounted(() => {
    $1t.info.value.platforms.sort((a, b) => {
        let x = $1t.config.value.platforms.indexOf(a.platform.id);
        let y = $1t.config.value.platforms.indexOf(b.platform.id);
        if (x == -1) x = 1000;
        if (y == -1) y = 1000;
        return x - y;
    });
});

</script>

<style lang='scss'>
.card {
    max-width: 500px;
    min-width: 400px;
    user-select: none;
    cursor: grab;
}
.card:active {
    cursor: grabbing;
}
.cb svg {
    color: #000;
}
.text-subtitle3 {
    font-size: var(--fs-sm);
}
</style>