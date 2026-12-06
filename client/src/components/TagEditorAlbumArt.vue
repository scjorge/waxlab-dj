<template>
    <!-- Image -->
    <q-img
        :src='image.data'
        class='albumart clickable'
        @click='emit("click")'
    ></q-img>

    <!-- Meta -->
    <div class='q-pt-sm q-mb-md'>
        <div class='text-caption'>{{image.kind}}</div>
        <div class='text-caption'>{{image.description}}</div>
        <div class='text-subtitle3 text-grey-6 monospace'>{{image.mime}} {{image.width}}x{{image.height}}</div>
        <div class='row wl-gap-sm q-mt-xs q-pt-sm'>
            <q-btn dense unelevated color='primary' text-color='black' icon='mdi-image-edit-outline' class='rounded-borders q-px-md text-weight-medium' :loading='picking' @click='replaceFromPicker'>
                {{ t('tagEditor.replaceImage') }}
            </q-btn>
            <q-btn dense unelevated color='red' class='rounded-borders q-px-md text-weight-medium' @click='emit("remove")'>{{ t('tagEditor.remove') }}</q-btn>
        </div>
    </div>
</template>

<script lang='ts' setup>
import { PropType, ref } from 'vue';
import { pickCoverImage } from '../scripts/albumart';
import { useI18n } from '../scripts/i18n';

interface TagEditorImage {
    mime: string,
    data?: string,
    kind?: string,
    description: string,
    width: number,
    height: number
};

const { image } = defineProps({ image: { type: Object as PropType<TagEditorImage>, required: true }});
const emit = defineEmits(['click', 'remove', 'replace']);
const { t } = useI18n();
const picking = ref(false);

/// Choose a new image with the native picker and replace this one
async function replaceFromPicker() {
    if (picking.value) return;
    picking.value = true;
    try {
        const picked = await pickCoverImage();
        if (!picked) return;
        emit('replace', {
            data: picked.data,
            mime: picked.mime,
            description: image.description ?? '',
            kind: image.kind,
            width: picked.width,
            height: picked.height,
        });
    } finally {
        picking.value = false;
    }
}

</script>

<style lang='scss' scoped>



</style>