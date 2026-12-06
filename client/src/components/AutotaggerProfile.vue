<template>
    <div class='row items-center no-wrap'>
        <!-- Save current profile -->
        <div>
            <q-btn round flat icon='mdi-content-save' @click='saveProfile'></q-btn>
        </div>
        <!-- Save as -->
        <div>
            <q-btn round flat icon='mdi-content-save-edit' @click='saveAs'></q-btn>
        </div>
        <!-- New one -->
        <div>
            <q-btn round flat icon='mdi-plus' @click='newProfile'></q-btn>
        </div>
        <!-- Delete -->
        <div>
            <q-btn round flat icon='mdi-delete' color='red' @click='removeProfile'></q-btn>
        </div>

        <q-select
            :options='profiles'
            dense
            outlined
            v-model='$1t.settings.value.autoTaggerProfile'
            :label='t("qt.atModal.profile")'
            class='col-auto q-ml-sm atp-select'
            @update:model-value="loadProfile"
            popup-content-class='no-shadow'
        ></q-select>
    </div>
</template>


<script lang='ts' setup>
import { Dialog } from 'quasar';
import { computed } from 'vue';
import { AutotaggerConfig } from '../scripts/autotagger';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';

const $1t = get1t();
const { t } = useI18n();

/// Save current profile as new profile
function saveAs() {
    Dialog.create({
        title: t('at.profile.saveAs'),
        message: t('at.profile.namePrompt'),
        prompt: {
            model: '',
            type: 'text'
        },
        cancel: true,
    }).onOk(name => {
        $1t.settings.value.saveATProfile(name, $1t.config.value);
        $1t.loadATProfile(name);
        $1t.saveSettings();
    });
}

/// Create new profile
function newProfile() {
    Dialog.create({
        title: t('at.profile.create'),
        message: t('at.profile.namePrompt'),
        prompt: {
            model: '',
            type: 'text'
        },
        cancel: true,
    }).onOk(name => {
        $1t.settings.value.saveATProfile(name, new AutotaggerConfig());
        $1t.loadATProfile(name);
        $1t.saveSettings();
    });
}

/// Delete this profile
function removeProfile() {
    let i = $1t.settings.value.autoTaggerProfiles.findIndex(p => p.name == $1t.settings.value.autoTaggerProfile);
    if (i == -1) return;
    $1t.settings.value.autoTaggerProfiles.splice(i, 1);
    $1t.settings.value.autoTaggerProfile = 'Default';
    $1t.saveSettings();
}

/// Load selected profile
function loadProfile() {
    $1t.loadATProfile($1t.settings.value.autoTaggerProfile);
    $1t.saveSettings(false);
}

/// Save current profile
function saveProfile() {
    $1t.settings.value.saveATProfile($1t.settings.value.autoTaggerProfile, $1t.config.value);
    $1t.saveSettings();
}

/// Get profiles list
const profiles = computed(() => {
    let profiles = $1t.settings.value.autoTaggerProfiles.map(p => p.name);
    return profiles;
});

</script>

<style scoped>
/* The profile select between its buttons: wide enough for a name, never past the row */
.atp-select { min-width: 150px; max-width: var(--field-lg); }
</style>
