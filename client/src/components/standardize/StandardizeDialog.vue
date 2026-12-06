<!-- Library standardize (spec docs/specs/library-standardize.md): pick or edit a profile, choose
     where it runs, then simulate or start it (it runs in the background) -->
<template>
<WlDialog v-model='state.open' size='lg' icon='mdi-auto-fix' :title='t("std.title")' data-test='std-dialog'>
    <div class='text-caption text-grey-4'>{{ t('std.desc') }}</div>

    <WlSection :title='t("std.profiles")'>
        <div class='row no-wrap items-center wl-gap-sm'>
            <q-select
                v-if='profile'
                class='col'
                :model-value='profile.name'
                :options='names'
                dense outlined dark options-dark
                data-test='std-profile-select'
                @update:model-value='selectProfile'
            />
            <div v-else class='col text-caption text-grey-5'>{{ t('std.noProfiles') }}</div>
            <q-btn flat dense no-caps color='primary' icon='mdi-plus' :label='t("std.newProfile")' data-test='std-new' @click='addProfile()' />
            <template v-if='profile'>
                <q-btn flat round dense color='grey-4' icon='mdi-content-copy' @click='addProfile(profile)'>
                    <q-tooltip>{{ t('std.duplicate') }}</q-tooltip>
                </q-btn>
                <q-btn flat round dense color='red-4' icon='mdi-delete-outline' data-test='std-delete' @click='confirmDelete = true'>
                    <q-tooltip>{{ t('std.delete') }}</q-tooltip>
                </q-btn>
            </template>
        </div>
        <q-input
            v-if='profile'
            v-model='name'
            :label='t("std.name")'
            dense outlined dark
            data-test='std-name'
            @blur='rename' @keyup.enter='rename'
        />
    </WlSection>

    <WlSection v-if='profile' :title='t("std.steps")'>
        <StandardizeSteps :profile='profile' :tools='tools' @change='updateProfile' />
    </WlSection>

    <WlSection v-if='profile' :title='t("std.scope")'>
        <WlSegmented v-model='state.scope' :options='scopeOptions' data-test='std-scope' />
        <template v-if='state.scope === "folder"'>
            <ToolInputExplorer v-model='state.folder' :folders-only='true' :label='t("std.scopeFolder")' />
            <div v-if='folderOutside' class='text-caption text-warning'>{{ t('std.folderOutside') }}</div>
        </template>
    </WlSection>

    <div v-if='issueTexts.length' class='wl-stack-xs' data-test='std-issues'>
        <div v-for='text in issueTexts' :key='text' class='text-caption text-warning row no-wrap items-center wl-gap-xs'>
            <q-icon name='mdi-alert-outline' /> <span>{{ text }}</span>
        </div>
    </div>

    <template #actions>
        <q-btn flat no-caps color='grey-4' :label='t("std.simulate")' :disable='!canStart' data-test='std-simulate' @click='startStandardize(true)' />
        <q-btn unelevated no-caps color='primary' text-color='black' :label='t("std.start")' :disable='!canStart' data-test='std-start' @click='confirmStart = true' />
    </template>
</WlDialog>

<WlDialog v-model='confirmStart' size='sm' :title='t("std.confirmTitle")' data-test='std-confirm'>
    <div v-if='state.scope === "library"' class='text-body2'>{{ t('std.confirmLibrary') }}</div>
    <div class='text-body2'>{{ t('std.confirmChanges') }}</div>
    <ul class='std-changes text-body2'>
        <li v-for='tool in changes' :key='tool'>{{ t(`std.change.${tool}`) }}</li>
    </ul>
    <div class='text-caption text-grey-5'>{{ t('std.confirmSimulate') }}</div>
    <template #actions>
        <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' v-close-popup />
        <q-btn unelevated no-caps color='primary' text-color='black' :label='t("std.start")' data-test='std-confirm-start' @click='confirmed' />
    </template>
</WlDialog>

<WlDialog v-model='confirmDelete' size='sm' :title='t("std.delete")'>
    <div class='text-body2'>{{ t('std.deleteConfirm', { name: profile?.name ?? '' }) }}</div>
    <template #actions>
        <q-btn flat no-caps color='grey-4' :label='t("common.cancel")' v-close-popup />
        <q-btn unelevated no-caps color='red' :label='t("std.delete")' data-test='std-delete-confirm' @click='deleted' />
    </template>
</WlDialog>
</template>

<script lang='ts' setup>
import { computed, ref, watch } from 'vue';
import { changingSteps, isInLibrary, profileIssues, type ProfileIssue } from '../../logic/standardize';
import { useI18n } from '../../scripts/i18n';
import { settings } from '../../stores/settings';
import {
    addProfile, deleteProfile, profiles, selectProfile, selectedProfile, standardizeState as state, startStandardize,
    toolProfiles, updateProfile,
} from '../../stores/standardize';
import ToolInputExplorer from '../ToolInputExplorer.vue';
import { WlDialog, WlSection, WlSegmented } from '../ui';
import StandardizeSteps from './StandardizeSteps.vue';

const { t } = useI18n();
const confirmStart = ref(false);
const confirmDelete = ref(false);

const profile = computed(() => selectedProfile());
const names = computed(() => profiles().map(p => p.name));
const tools = computed(() => toolProfiles());
const name = ref('');
watch(() => profile.value?.name, (n) => { name.value = n ?? ''; }, { immediate: true });

const scopeOptions = computed(() => [
    { value: 'library' as const, label: t('std.scopeLibrary') },
    { value: 'folder' as const, label: t('std.scopeFolder') },
]);

const folderOutside = computed(() =>
    !isInLibrary(state.value.folder, settings.value.libraryRoots, settings.value.libraryExcluded),
);

const issues = computed<ProfileIssue[]>(() => (profile.value ? profileIssues(profile.value, tools.value) : []));
const issueTexts = computed(() => issues.value.map(i => {
    if (i.kind === 'missingProfile') return t('std.issue.missingProfile', { tool: t(`std.step.${i.tool}`), profile: i.profile });
    return t(`std.issue.${i.kind}`);
}));
const canStart = computed(() =>
    !!profile.value && issues.value.length === 0 && (state.value.scope === 'library' || !folderOutside.value),
);
const changes = computed(() => (profile.value ? changingSteps(profile.value, tools.value) : []));

function rename() {
    if (profile.value && name.value.trim() !== profile.value.name) updateProfile({ ...profile.value, name: name.value });
    name.value = profile.value?.name ?? '';
}

function confirmed() {
    confirmStart.value = false;
    startStandardize(false);
}

function deleted() {
    if (profile.value) deleteProfile(profile.value.name);
    confirmDelete.value = false;
}
</script>

<style scoped>
/* The list of changing steps sits flush with the text around it */
.std-changes { margin: 0; padding-left: var(--space-5); }
</style>
