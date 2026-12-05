<template>
<div>
<div class='text-uppercase text-primary text-subtitle1 text-bold q-mb-xs text-center'>{{ t('transfer.settings') }}</div>
<div class='text-caption text-grey-5 text-center q-mb-md'>{{ t('transfer.backgroundNote') }}</div>

<div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-sm q-mb-xs'>{{ t('transfer.conflictPolicy') }}</div>
<q-option-group
    v-model='transferState.preferences.conflictPolicy'
    :options='conflictOptions'
    color='primary'
    dense
    class='q-mb-md text-body2'
    @update:model-value='persistTransferPrefs'
/>

<q-separator class='q-my-md' color='darker' />

<div class='q-mb-md'>
    <q-toggle
        v-model='transferState.preferences.verifyChecksum'
        :label='t("transfer.verifyChecksum")'
        color='primary'
        @update:model-value='persistTransferPrefs'
    />
    <div class='text-caption text-grey-5 q-ml-xl'>
        {{ t('transfer.verifyChecksumTip') }}
    </div>
</div>

<div>
    <q-toggle
        v-model='transferState.preferences.sanitizeFatNames'
        :label='t("transfer.sanitizeFat")'
        color='primary'
        @update:model-value='persistTransferPrefs'
    />
    <div class='text-caption text-grey-5 q-ml-xl'>
        {{ t('transfer.sanitizeFatTip') }}
    </div>
</div>
</div>
</template>

<script lang='ts' setup>
// Settings, Explorer tab: how transfers handle name conflicts and run (6.3, from Settings)
import { computed } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { saveTransferPreferences, transferState } from '../../scripts/transfers';

const { t } = useI18n();

const conflictOptions = computed(() => [
    { label: t('transfer.conflictRename'), value: 'rename' },
    { label: t('transfer.conflictSkipIdentical'), value: 'skipIdentical' },
    { label: t('transfer.conflictOverwrite'), value: 'overwrite' },
]);

function persistTransferPrefs() {
    saveTransferPreferences(transferState.value.preferences);
}
</script>
