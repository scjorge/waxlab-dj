<template>
<div class='at-root'>

    <!-- Sub-tabs: Executar / Perfis -->
    <q-tabs
        v-model='activeTab'
        dense
        active-color='primary'
        indicator-color='primary'
        align='center'
        class='bg-darker text-grey-5 at-subtabs'
    >
        <q-tab name='profiles' icon='mdi-tune-variant' :label='t("at.tabProfiles")' />
        <q-tab name='run' icon='mdi-play-circle-outline' :label='t("at.tabRun")' />
    </q-tabs>

    <!-- TAB: EXECUTAR -->
    <div v-if='activeTab === "run"' class='at-run-container'>
        <div class='at-run-inner'>
            <!-- Input -->
            <div class='text-center'>
                <div class='text-subtitle2 text-bold text-primary'>{{ t('at.selectInput') }}</div>
                <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('renamer.ioHint') }}</div>

                <div class='row justify-center input' style='max-width: 725px; margin: auto;'>
                    <div class='col-1'></div>
                    <q-input filled class='col-10' :label='t("at.path")' v-model='$1t.config.value.path'>
                        <template v-slot:append>
                            <q-btn round dense flat icon='mdi-open-in-app' class='text-grey-4' @click='browseInput'></q-btn>
                        </template>
                    </q-input>
                    <div class='col-1'>
                        <q-icon name='mdi-help-circle-outline text-grey-6' class='path-tooltip q-mx-sm q-pt-md q-mt-xs'>
                            <q-tooltip>{{ t('at.subfoldersIncluded') }}</q-tooltip>
                        </q-icon>
                    </div>
                </div>

                <!-- Drag and drop playlist -->
                <div class='row justify-center input' style='max-width: 725px; margin: auto;'>
                    <div class='col-1'></div>
                    <PlaylistDropZone
                        :value='$1t.autoTaggerPlaylist'
                        @update:model-value='(p) => $1t.autoTaggerPlaylist.value = p'
                        class='q-my-sm q-pt-md q-pb-md col-10'
                    ></PlaylistDropZone>
                    <div class='col-1'>
                        <q-icon name='mdi-help-circle-outline text-grey-6' class='playlist-tooltip q-mx-sm q-mt-xl q-pt-sm'>
                            <q-tooltip>{{ t('at.playlistExt') }}</q-tooltip>
                        </q-icon>
                    </div>
                </div>
            </div>

            <q-separator class='q-mx-auto q-my-lg' style='max-width: 560px;' color='dark' />

            <!-- Profile picker -->
            <div class='at-run-profile-box'>
                <div class='text-subtitle2 text-bold text-primary text-center q-mb-xs'>{{ t('at.profiles') }}</div>
                <div class='text-subtitle2 text-grey-6 text-center q-mb-md'>{{ t('qt.atModal.profile') }}</div>

                <div class='row items-center q-gutter-sm'>
                    <q-select
                        filled
                        dense
                        class='col'
                        v-model='$1t.settings.value.autoTaggerProfile'
                        :options='profileNames'
                        :label='t("qt.atModal.profile")'
                        popup-content-class='no-shadow'
                        @update:model-value='onSelectProfile'
                    />
                    <q-btn
                        outline
                        dense
                        no-caps
                        color='primary'
                        icon='mdi-tune-variant'
                        class='q-px-sm'
                        :label='t("at.editProfiles")'
                        @click='activeTab = "profiles"'
                    />
                </div>

                <div class='q-pa-sm bg-darker rounded-borders text-caption q-mt-sm' style='border: 1px solid rgba(255,255,255,0.08);'>
                    <div class='text-grey-4'>
                        <span class='text-grey-6'>{{ t('qt.atModal.platforms') }}</span>
                        <span v-if='$1t.config.value.platforms.length > 0' class='text-white q-ml-xs'>
                            {{ $1t.config.value.platforms.join(' → ') }}
                        </span>
                        <span v-else class='text-red-4 q-ml-xs'>{{ t('qt.atModal.none') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>Tags:</span>
                        <span class='text-white q-ml-xs'>{{ t('qt.atModal.selected', { count: $1t.config.value.tags.length }) }}</span>
                    </div>
                </div>

                <!-- Start button -->
                <div class='row justify-center items-center q-gutter-sm q-mt-lg'>
                    <q-btn
                        push
                        color='primary'
                        text-color='black'
                        icon='mdi-play'
                        class='q-px-lg text-weight-bold'
                        :label='t("at.startTagging")'
                        :disable='!canStart'
                        @click='startTagging'
                    />
                    <q-btn flat round icon='mdi-console' color='grey-6' @click='cliDialog = true'>
                        <q-tooltip>{{ t('at.cliConfig') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>
        </div>
    </div>

    <!-- TAB: PERFIS -->
    <div v-if='activeTab === "profiles"'>
        <q-stepper
            v-model='step'
            header-nav
            color='primary'
            animated
            alternative-labels
            flat
            class='bg-darker'
            v-if='!$1t.settings.value.autoTaggerSinglePage'>

            <!-- Platforms -->
            <q-step
                :name='0'
                :title='t("at.selectPlatforms")'
                :done='step > 0 && $1t.config.value.platforms.length > 0'
                icon='mdi-web'
                :error='step > 0 && $1t.config.value.platforms.length == 0'
                class='text-center step'>

                <div class='text-subtitle2 text-bold text-primary'>{{ t('at.selectPlatformsTitle') }}</div>
                <div class='text-subtitle2 text-grey-6'>{{ t('at.selectPlatformsHint') }}</div>
                <AutotaggerPlatforms></AutotaggerPlatforms>
            </q-step>

            <!-- Platform Specific -->
            <q-step
                :name='1'
                :title='t("at.platformSettings")'
                :done='step > 1'
                icon='mdi-tune'
                class='text-center step'>

                <AutotaggerPlatformSpecific class='q-mb-xl'></AutotaggerPlatformSpecific>
            </q-step>

            <!-- Tags -->
            <q-step
                :name='2'
                :title='t("at.tagsOnly")'
                :done='step > 2'
                icon='mdi-label-multiple'
                class='text-center step'>

                <AutotaggerTags tags-only class='q-px-xl q-mx-xl q-mb-xl'></AutotaggerTags>
            </q-step>

            <!-- Advanced -->
            <q-step
                :name='3'
                :title='t("at.advanced")'
                :done='step > 3'
                icon='mdi-cog'
                class='text-center step'>

                <div class='text-subtitle2 text-bold text-primary'>{{ t('at.advanced') }}</div>
                <span class='text-subtitle2 text-grey-6'>{{ t('at.miscOptions') }}</span>
                <br>
                <AutotaggerAdvanced class='q-mt-xs q-mb-xl'></AutotaggerAdvanced>
            </q-step>

        </q-stepper>

        <!-- Stepper bar -->
        <div class='at-stepper-bar row items-center no-wrap q-px-md' v-if='!$1t.settings.value.autoTaggerSinglePage'>
            <div class='col row items-center no-wrap' style='min-width: 0;'>
                <AutotaggerProfile v-if='$1t.settings.value.showAutoTaggerProfiles'></AutotaggerProfile>
            </div>

            <div class='col-auto row align-center items-center justify-center content-center q-px-md'>
                <div>
                    <q-btn dense push color='primary' class='rounded-borders q-px-md q-mt-xs text-black text-weight-medium' @click='step += 1' v-if='step < 3'>
                        {{ t('at.next') }}
                    </q-btn>
                    <q-btn dense push color='primary' icon='mdi-play-circle-outline' class='rounded-borders q-px-md q-mt-xs text-black text-weight-medium' @click='activeTab = "run"' v-else>
                        {{ t('at.goToRun') }}
                    </q-btn>
                </div>
            </div>

            <div class='col'></div>
        </div>

        <!-- Single page -->
        <div v-if='$1t.settings.value.autoTaggerSinglePage' class='text-center'>
            <div class='row q-mx-xl'>
                <div class='col q-px-xl'>
                    <AutotaggerTags tags-only class='q-mt-md'></AutotaggerTags>
                    <AutotaggerAdvanced class='q-mt-md'></AutotaggerAdvanced>
                </div>
                <div class='col q-px-xl'>
                    <div class='q-mt-md text-subtitle2 text-bold text-primary'>{{ t('at.profilesTitle') }}</div>
                    <div class='text-subtitle2 text-grey-6'>{{ t('at.profilesDesc') }}</div>
                    <div class='row justify-center'>
                        <AutotaggerProfile style='width: 400px;' class='q-mt-md' v-if='$1t.settings.value.showAutoTaggerProfiles'></AutotaggerProfile>
                    </div>
                    <div class='q-my-lg'></div>
                    <div class='q-mt-md text-subtitle2 text-bold text-primary'>{{ t('at.selectPlatformsTitle') }}</div>
                    <div class='text-subtitle2 text-grey-6'>{{ t('at.selectPlatformsHint') }}</div>
                    <AutotaggerPlatforms dense></AutotaggerPlatforms>
                    <AutotaggerPlatformSpecific></AutotaggerPlatformSpecific>
                </div>
            </div>
        </div>
    </div>

    <!-- CLI Dialog -->
    <q-dialog v-model='cliDialog'>
        <CliDialog :config='$1t.config.value' command='autotagger'></CliDialog>
    </q-dialog>
</div>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';

import AutotaggerPlatforms from '../components/AutotaggerPlatforms.vue';
import AutotaggerTags from '../components/AutotaggerTags.vue';
import AutotaggerPlatformSpecific from '../components/AutotaggerPlatformSpecific.vue';
import AutotaggerAdvanced from '../components/AutotaggerAdvanced.vue';
import AutotaggerProfile from '../components/AutotaggerProfile.vue';
import PlaylistDropZone from '../components/PlaylistDropZone.vue';
import CliDialog from '../components/CliDialog.vue';

const $1t = get1t();
const { t } = useI18n();
const $router = useRouter();
const activeTab = ref<'run' | 'profiles'>('profiles');
const step = ref(0);
const cliDialog = ref(false);

const profileNames = computed(() =>
    $1t.settings.value.autoTaggerProfiles.map((p: any) => p.name)
);

function browseInput() {
    $1t.browse('at', $1t.config.value.path);
}

function onSelectProfile(name: string) {
    $1t.loadATProfile(name);
    $1t.saveSettings(false);
}

async function startTagging() {
    // Save settings
    $1t.saveSettings();
    $1t.config.value.type = 'autoTagger';

    // Tag playlist rather than folder
    let playlist: any = null;
    if ($1t.autoTaggerPlaylist.value && $1t.autoTaggerPlaylist.value.data)
        playlist = $1t.autoTaggerPlaylist.value;

    // Spotify auth
    if ($1t.settings.value.audioFeatures.spotifyClientId && $1t.settings.value.audioFeatures.spotifyClientSecret) {
        $1t.config.value.spotify = {
            clientId: $1t.settings.value.audioFeatures.spotifyClientId,
            clientSecret: $1t.settings.value.audioFeatures.spotifyClientSecret
        }
    } else {
        $1t.config.value.spotify = undefined;
    }

    // Start bit later because router wouldn't redirect
    setTimeout(() => {
        $1t.send('startTagging', {
            config: $1t.config.value,
            playlist
        });
    }, 100);

    // Go to status page
    setTimeout(async () => {
        await $router.push('/autotagger/status');
    }, 10);

}

const canStart = computed(() => (($1t.config.value.path || ($1t.autoTaggerPlaylist.value && $1t.autoTaggerPlaylist.value.data)) 
    && $1t.config.value.platforms.length > 0) ? true : false);

</script>


<style lang='scss'>
.at-root {
    height: calc(100vh - 96px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.at-subtabs {
    flex-shrink: 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.at-run-container {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 28px 24px 48px;
    background: #121316;
}
.at-run-inner {
    max-width: 720px;
    margin: 0 auto;
}
.at-run-profile-box {
    max-width: 526px;
    margin: 0 auto;
}
.step {
    min-height: calc(100vh - 280px);
    max-height: calc(100vh - 280px);
    overflow-y: auto;
    background: #121316;
}
.q-stepper__step-inner {
    background: #121316;
}

.input {
    max-width: 526px;
    margin: auto;
    margin-top: 8px;
    padding-left: 16px;
    padding-right: 16px;
}

.select {
    max-width: 526px;
    margin: auto;
    margin-top: 8px;
    padding-left: 16px;
    padding-right: 16px;
}

.slider {
    max-width: 550px !important;
}

.at-stepper-bar {
    width: 100%;
    position: absolute;
    height: 64px;
    bottom: 0%;
    background-color: var(--q-accent);
}
</style>