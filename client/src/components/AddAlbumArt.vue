<template>
<!-- Add a picture to the file open in the tag editor: its type, description and image -->
<WlDialog v-model='open' size='sm' :title='t("tagEditor.addArtTitle")' @hide='reset'>
    <q-select
        filled
        dense
        :label='t("tagEditor.type")'
        :options='types'
        v-model='type'
        popup-content-class='no-shadow'
    ></q-select>
    <q-input
        filled
        dense
        :label='t("tagEditor.description")'
        v-model='description'
    ></q-input>
    <div class='aa-drop justify-center text-center row items-center clickable' @click='choose'>
        <q-img v-if='image' :src='image' class='aa-image'></q-img>
        <span class='text-grey-7 text-body2' v-if='!image'>{{ t('tagEditor.noImage') }}</span>
    </div>
    <q-btn dense unelevated color='primary' text-color='black' icon='mdi-image-search-outline' class='self-start rounded-borders q-px-md text-weight-medium' :loading='picking' @click='choose'>
        {{ t('tagEditor.chooseImage') }}
    </q-btn>
    <template #actions>
        <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' v-close-popup />
        <q-btn v-if='type && image' unelevated no-caps color='primary' text-color='black' :label='t("tagEditor.add")' @click='add' />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { pickCoverImage, type PickedCover } from '../scripts/albumart';
import { useI18n } from '../scripts/i18n';
import { WlDialog } from './ui';

const { t } = useI18n();
const picking = ref(false);
const type = ref<string | undefined>();
const image = ref<string | undefined>();
const picked = ref<PickedCover | null>(null);
const description = ref<string | undefined>();
const { types } = defineProps({
    types: { type: Array, required: true }
});
const emit = defineEmits(['save']);
const open = defineModel<boolean>({ default: false });

/** Every opening starts empty */
function reset() {
    type.value = undefined;
    image.value = undefined;
    picked.value = null;
    description.value = undefined;
}

async function choose() {
    if (picking.value) return;
    picking.value = true;
    try {
        const res = await pickCoverImage();
        if (!res) return;
        picked.value = res;
        image.value = res.dataUrl;
    } finally {
        picking.value = false;
    }
}

function add() {
    const p = picked.value!;
    emit("save", {
        data: p.data,
        mime: p.mime,
        description: description.value ?? '',
        kind: type.value,
        width: p.width,
        height: p.height,
    });
    open.value = false;
}

</script>

<style scoped>
/* A square drop area the size of a cover thumbnail */
.aa-drop { height: 200px; width: 200px; border: 1px dashed rgba(255, 255, 255, 0.2); border-radius: var(--radius-md); }
.aa-image { height: 200px; }
</style>
