<template>
    <q-card>
        <q-card-section>
            <div class='text-h6'>{{ t('tagEditor.addArtTitle') }}</div>
        </q-card-section>
        <q-card-section>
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
                class='q-mt-sm'
            ></q-input>
            <div
                style='height: 200px; width: 200px; border: 1px dashed rgba(255,255,255,0.2); border-radius: var(--radius-md);'
                class='justify-center text-center row items-center q-mt-md clickable'
                @click='choose'
            >
                <q-img v-if='image' :src='image' style='height: 200px;'></q-img>
                <span class='text-grey-7 text-body2' v-if='!image'>{{ t('tagEditor.noImage') }}</span>
            </div>
            <q-btn dense unelevated color='primary' text-color='black' icon='mdi-image-search-outline' class='rounded-borders q-px-md q-mt-sm text-weight-medium' :loading='picking' @click='choose'>
                {{ t('tagEditor.chooseImage') }}
            </q-btn>
        </q-card-section>
        <q-card-section class='justify-around row'>
            <q-btn color='red' @click='$emit("close")'>
                {{ t('common.cancel') }}
            </q-btn>
            <q-btn v-if='type && image' color='primary' @click='add'>
                {{ t('tagEditor.add') }}
            </q-btn>
        </q-card-section>
    </q-card>
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import { pickCoverImage, type PickedCover } from '../scripts/albumart';
import { useI18n } from '../scripts/i18n';

const { t } = useI18n();
const picking = ref(false);
const type = ref<string | undefined>();
const image = ref<string | undefined>();
const picked = ref<PickedCover | null>(null);
const description = ref<string | undefined>();
const { types } = defineProps({
    types: { type: Array, required: true }
});
const emit = defineEmits(['save', 'close']);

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
    emit("close");
}

</script>