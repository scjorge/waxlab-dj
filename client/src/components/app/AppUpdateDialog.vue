<!-- A new version is out: its changelog, and installing it from here or opening the release page -->
<template>
<WlDialog v-model='open' size='md' :persistent='updating' :title='t("app.newUpdate")'>
    <template v-if='update'>
        <div class='text-center'>
            <div class='text-h6 text-weight-bold text-primary monospace'>{{ update.version }}</div>
        </div>
        <div v-if='update.changelog' class='dj-pill-group text-body2 text-grey-4 q-pa-sm text-left app-update-changelog'>{{ update.changelog }}</div>
        <div v-if='updating || statusText' class='dj-pill-group q-pa-sm'>
            <div class='text-caption text-grey-3 q-mb-xs'>{{ statusText }}</div>
            <q-linear-progress v-if='updating' indeterminate color='primary' />
        </div>
    </template>
    <template v-if='update' #actions>
        <q-btn flat no-caps color='grey-4' :disable='updating' @click='$1t.url(update.url)'>
            {{ t('app.openGithub') }}
        </q-btn>
        <q-btn v-if='update.assetUrl' unelevated no-caps color='primary' text-color='black' class='text-weight-bold' :loading='updating' :disable='updating' @click='emit("install")'>
            {{ t('app.updateNow') }}
        </q-btn>
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { WlDialog } from '../ui';

export interface AppUpdate { url: string; version: string; changelog: string; assetUrl?: string }

defineProps<{ update?: AppUpdate; updating: boolean; statusText: string }>();
const emit = defineEmits<{ (e: 'install'): void }>();
const open = defineModel<boolean>({ default: false });
const $1t = get1t();
const { t } = useI18n();
</script>

<style scoped>
/* A long changelog scrolls inside its box instead of stretching the dialog */
.app-update-changelog { white-space: pre-wrap; max-height: 220px; overflow-y: auto; }
</style>
