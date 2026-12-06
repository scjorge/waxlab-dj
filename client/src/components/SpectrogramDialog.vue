<!-- Spectrogram of one file, rendered by the backend (/spectrogram); used by Tag and Playlists -->
<template>
    <WlDialog v-model="open" size="xl" :closable="false">
        <template #title>
            <div class="text-subtitle2 text-bold text-primary">{{ t('qt.spectrogram.title') }}</div>
            <WlPathText :value="path" class="text-caption text-grey-5 block" />
        </template>
        <template #header-extra>
            <WlSegmented v-model="scale" dense :options="scaleOptions" class="spec-scale" />
        </template>
        <div class="text-center">
            <div v-if="loading" class="q-py-xl">
                <q-spinner color="primary" size="40px" />
                <div class="text-caption text-grey-5 q-mt-sm">{{ t('qt.spec.generating') }}</div>
            </div>
            <div v-if="error" class="text-red text-body2 q-py-lg">
                {{ error }}
            </div>
            <img
                v-if="url && !error"
                v-show="!loading"
                :src="url"
                class="spec-image"
                @load="loading = false"
                @error="loading = false; error = 'Failed to generate spectrogram (ensure ffmpeg is installed).'"
            />
        </div>
        <template #actions>
            <q-btn flat color="primary" :label="t('common.close')" v-close-popup />
        </template>
    </WlDialog>
</template>

<script lang="ts" setup>
import { computed, ref, watch } from 'vue';
import { useI18n } from '../scripts/i18n';
import { httpUrl } from '../scripts/utils';
import { WlDialog, WlPathText, WlSegmented } from './ui';

const props = defineProps<{ defaultScale?: 'lin' | 'log' }>();
const { t } = useI18n();

const open = ref(false);
const path = ref('');
const scale = ref<'lin' | 'log'>(props.defaultScale ?? 'lin');
const scaleOptions = computed<{ value: 'lin' | 'log'; label: string }[]>(() => [
    { value: 'lin', label: t('qt.spec.linear') },
    { value: 'log', label: t('qt.spec.log') },
]);
const loading = ref(false);
const error = ref<string | undefined>(undefined);
const url = computed(() => {
    if (!open.value || !path.value) return '';
    return `${httpUrl()}/spectrogram?path=${encodeURIComponent(path.value)}&scale=${scale.value}`;
});

// A new file or scale means a new image to wait for
watch([path, scale], () => {
    if (open.value) {
        loading.value = true;
        error.value = undefined;
    }
});

function show(p: string) {
    path.value = p;
    loading.value = true;
    error.value = undefined;
    open.value = true;
}
defineExpose({ show });
</script>

<style scoped>
/* Two short labels: the toggle stays compact beside the title */
.spec-scale { width: 160px; }
.spec-image { max-width: 100%; border-radius: var(--radius-sm); }
</style>
