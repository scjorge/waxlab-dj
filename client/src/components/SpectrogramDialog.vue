<!-- Spectrogram of one file, rendered by the backend (/spectrogram); used by Tag and Playlists -->
<template>
    <q-dialog v-model="open">
        <q-card style="min-width: 780px; max-width: 92vw;">
            <q-card-section class="row items-center justify-between q-pb-sm">
                <div>
                    <div class="text-subtitle2 text-bold text-primary">{{ t('qt.spectrogram.title') }}</div>
                    <div class="text-caption text-grey-5 monospace">{{ path }}</div>
                </div>
                <q-btn-toggle
                    v-model="scale"
                    dense
                    no-caps
                    unelevated
                    toggle-color="primary"
                    text-color="grey-4"
                    toggle-text-color="black"
                    :options='[
                        { label: t("qt.spec.linear"), value: "lin" },
                        { label: t("qt.spec.log"), value: "log" }
                    ]'
                />
            </q-card-section>
            <q-card-section class="q-pt-xs text-center">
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
                    style="max-width: 100%; border-radius: var(--radius-sm);"
                    @load="loading = false"
                    @error="loading = false; error = 'Failed to generate spectrogram (ensure ffmpeg is installed).'"
                />
            </q-card-section>
            <q-card-actions align="right">
                <q-btn flat color="primary" :label="t('common.close')" v-close-popup />
            </q-card-actions>
        </q-card>
    </q-dialog>
</template>

<script lang="ts" setup>
import { computed, ref, watch } from 'vue';
import { useI18n } from '../scripts/i18n';
import { httpUrl } from '../scripts/utils';

const props = defineProps<{ defaultScale?: 'lin' | 'log' }>();
const { t } = useI18n();

const open = ref(false);
const path = ref('');
const scale = ref<'lin' | 'log'>(props.defaultScale ?? 'lin');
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
