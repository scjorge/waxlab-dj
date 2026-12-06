<template>
<WlDialog
    :model-value='imagePicker.open' size='2xl' icon='mdi-image-search-outline' :title='t("tagEditor.pickImageTitle")'
    @update:model-value='(v: boolean) => { if (!v) finish(null) }'
>
    <div class='row no-wrap image-picker-body'>
        <div class='col image-picker-explorer'>
            <ToolInputExplorer v-model='selected' images @confirm='confirmPath' />
        </div>

        <!-- Preview -->
        <div class='image-picker-preview column items-center justify-center'>
            <q-spinner v-if='loading' color='primary' size='28px' />
            <template v-else-if='preview'>
                <img :src='preview' class='image-picker-img' @load='onPreviewLoad' />
                <div class='text-caption text-grey-5 q-mt-sm text-center'>
                    <span v-if='dims'>{{ dims }} · </span>{{ fileName }}
                </div>
            </template>
            <div v-else-if='error' class='text-caption text-red-4 text-center q-px-sm'>{{ error }}</div>
            <div v-else class='column items-center text-grey-7'>
                <q-icon name='mdi-image-outline' size='48px' />
                <div class='text-caption q-mt-xs'>{{ t('tagEditor.noImageSelected') }}</div>
            </div>
        </div>
    </div>

    <template #actions>
        <div class='col text-caption text-grey-6'>{{ t('tagEditor.pickImageHint') }}</div>
        <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' @click='finish(null)' />
        <q-btn
            unelevated
            no-caps
            color='primary'
            text-color='black'
            icon='mdi-check'
            class='q-ml-sm text-weight-bold'
            :label='t("tagEditor.useImage")'
            :disable='!preview || loading'
            @click='finish(preview)'
        />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed, ref, watch } from 'vue';
import ToolInputExplorer from './ToolInputExplorer.vue';
import { WlDialog } from './ui';
import { imagePicker } from '../scripts/albumart';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';

const $1t = get1t();
const { t } = useI18n();

// Kept across openings so the picker reopens in the last folder used
const selected = ref('');
const preview = ref<string | null>(null);
const loading = ref(false);
const error = ref<string | null>(null);
const dims = ref('');

const fileName = computed(() => selected.value.split(/[/\\]/).pop() || '');

async function loadPreview(path: string): Promise<string | null> {
    preview.value = null;
    dims.value = '';
    error.value = null;
    if (!path) return null;
    loading.value = true;
    const res = await $1t.readImageFile(path);
    // A newer selection superseded this one
    if (selected.value !== path) return null;
    loading.value = false;
    if (res.error) error.value = res.error;
    preview.value = res.data;
    return res.data;
}

watch(selected, (p) => { loadPreview(p); });

// Reset the preview state each time the dialog opens, then preview the remembered selection
watch(() => imagePicker.value.open, (open) => {
    if (open && selected.value) loadPreview(selected.value);
});

function onPreviewLoad(e: Event) {
    const img = e.target as HTMLImageElement;
    dims.value = `${img.naturalWidth}×${img.naturalHeight}`;
}

async function confirmPath(path: string) {
    const data = preview.value && selected.value === path ? preview.value : await loadPreview(path);
    if (data) finish(data);
}

function finish(dataUrl: string | null) {
    const resolve = imagePicker.value.resolve;
    imagePicker.value = { open: false };
    // Drop the (possibly large) preview from memory once the dialog closes
    preview.value = null;
    resolve?.(dataUrl);
}
</script>

<style scoped>
.image-picker-body { gap: var(--space-5); }
.image-picker-explorer { min-width: 0; }
.image-picker-preview {
    width: 280px;
    flex-shrink: 0;
    height: 316px;
    background: #141518;
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-md);
    padding: 10px;
}
.image-picker-img {
    max-width: 100%;
    max-height: 250px;
    object-fit: contain;
    border-radius: var(--radius-sm);
}
</style>
