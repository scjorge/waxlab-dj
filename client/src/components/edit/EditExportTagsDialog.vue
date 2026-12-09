<!-- The tags of an Edit export, in a dialog of their own (opened from the export dialog). Saved
     into the open project, so each project exports with its own tags. -->
<template>
<WlDialog v-model='open' :title='t("edit.exp.tagsTitle")' size='sm'>
    <WlFormGrid>
        <q-input
            v-for='f in TAG_FIELDS'
            :key='f'
            v-model='draft[f]'
            :class='{ "wl-span-all": f === "title" }'
            :autofocus='f === "title"'
            dense filled clearable
            :label='t("edit.exp.tag." + f)'
        />
    </WlFormGrid>
    <template #actions>
        <q-btn flat no-caps :label='t("common.cancel")' color='wl-2' v-close-popup />
        <q-btn
            unelevated no-caps
            color='primary' text-color='black'
            :label='t("common.save")'
            class='text-weight-bold'
            @click='save'
        />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { reactive, watch } from 'vue';
import type { ExportTags } from '../../generated/protocol';
import { TAG_FIELDS, cleanTags } from '../../logic/exportOptions';
import { t } from '../../scripts/i18n';
import { WlDialog, WlFormGrid } from '../ui';

const open = defineModel<boolean>({ required: true });
const props = defineProps<{ tags: ExportTags }>();
const emit = defineEmits<{ save: [tags: ExportTags] }>();

/** The fields being edited: a copy, so Cancel leaves the tags as they were */
const draft = reactive<ExportTags>(cleanTags(props.tags));

watch(open, (isOpen) => {
    if (isOpen) Object.assign(draft, cleanTags(props.tags));
});

function save() {
    emit('save', cleanTags(draft));
    open.value = false;
}
</script>
