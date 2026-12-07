<template>
<div class='at-root'>

    <!-- Sub-tabs: Executar / Perfis -->
    <q-tabs
        v-model='activeTab'
        dense
        active-color='primary'
        indicator-color='primary'
        align='center'
        class='wl-bg-1 wl-text-2 at-subtabs'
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
                <div class='text-subtitle2 q-mb-md wl-text-2'>{{ t('tools.inputExplorerHint') }}</div>

                <div class='wl-page-narrow'>
                    <FolderPathField
                        v-model='$1t.config.value.path'
                        :label='t("tools.inputPathOrM3u")'
                        :folders-only='false'
                        @update:model-value='onToolPathChange'
                    />
                </div>
            </div>

            <q-separator class='q-mx-auto q-my-lg wl-page-narrow' color='dark' />

            <!-- Profile picker -->
            <div class='at-run-profile-box'>
                <div class='text-subtitle2 text-bold text-primary text-center q-mb-xs'>{{ t('at.profiles') }}</div>
                <div class='text-subtitle2 wl-text-2 text-center q-mb-md'>{{ t('qt.atModal.profile') }}</div>

                <div class='row items-center wl-gap-sm'>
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

                <div class='q-pa-sm wl-bg-1 rounded-borders text-caption q-mt-sm' style='border: 1px solid rgba(255,255,255,0.08);'>
                    <div class='wl-text-1'>
                        <span class='wl-text-2'>{{ t('qt.atModal.platforms') }}</span>
                        <span v-if='$1t.config.value.platforms.length > 0' class='text-white q-ml-xs'>
                            {{ $1t.config.value.platforms.join(' → ') }}
                        </span>
                        <span v-else class='text-red-4 q-ml-xs'>{{ t('qt.atModal.none') }}</span>
                    </div>
                    <div class='wl-text-1 q-mt-xs'>
                        <span class='wl-text-2'>Tags:</span>
                        <span class='text-white q-ml-xs'>{{ t('qt.atModal.selected', { count: $1t.config.value.tags.length }) }}</span>
                    </div>
                </div>

                <!-- Start button -->
                <div class='row justify-center items-center wl-gap-sm q-mt-lg q-pt-sm'>
                    <q-btn
                        unelevated
                        color='primary'
                        text-color='black'
                        icon='mdi-play'
                        class='q-px-lg text-weight-bold'
                        :label='t("common.start")'
                        :disable='!canStart'
                        @click='startTagging'
                    />
                    <q-btn flat round icon='mdi-console' color='wl-2' @click='cliDialog = true'>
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
            class='at-stepper'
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
                <div class='text-subtitle2 wl-text-2'>{{ t('at.selectPlatformsHint') }}</div>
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
                <span class='text-subtitle2 wl-text-2'>{{ t('at.miscOptions') }}</span>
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
                    <q-btn dense unelevated color='primary' class='rounded-borders q-px-md q-mt-xs text-black text-weight-medium' @click='step += 1' v-if='step < 3'>
                        {{ t('at.next') }}
                    </q-btn>
                    <q-btn dense unelevated color='primary' icon='mdi-play-circle-outline' class='rounded-borders q-px-md q-mt-xs text-black text-weight-medium' @click='activeTab = "run"' v-else>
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
                    <div class='text-subtitle2 wl-text-2'>{{ t('at.profilesDesc') }}</div>
                    <div class='row justify-center'>
                        <AutotaggerProfile class='q-mt-md at-profile' v-if='$1t.settings.value.showAutoTaggerProfiles'></AutotaggerProfile>
                    </div>
                    <div class='q-my-lg'></div>
                    <div class='q-mt-md text-subtitle2 text-bold text-primary'>{{ t('at.selectPlatformsTitle') }}</div>
                    <div class='text-subtitle2 wl-text-2'>{{ t('at.selectPlatformsHint') }}</div>
                    <AutotaggerPlatforms dense></AutotaggerPlatforms>
                    <AutotaggerPlatformSpecific></AutotaggerPlatformSpecific>
                </div>
            </div>
        </div>
    </div>

    <!-- CLI Dialog -->
    <CliDialog v-model='cliDialog' :config='$1t.config.value' command='autotagger' />
</div>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { busyWithJob } from '../stores/toolJobs';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { toUIPlaylist } from '../scripts/utils';

import AutotaggerPlatforms from '../components/AutotaggerPlatforms.vue';
import AutotaggerTags from '../components/AutotaggerTags.vue';
import AutotaggerPlatformSpecific from '../components/AutotaggerPlatformSpecific.vue';
import AutotaggerAdvanced from '../components/AutotaggerAdvanced.vue';
import AutotaggerProfile from '../components/AutotaggerProfile.vue';
import FolderPathField from '../components/FolderPathField.vue';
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

function onToolPathChange() {
    $1t.autoTaggerPlaylist.value = {} as any;
}

function onSelectProfile(name: string) {
    $1t.loadATProfile(name);
    $1t.saveSettings(false);
}

async function startTagging() {
    if (busyWithJob()) return;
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
            config: { ...$1t.config.value, type: 'autoTagger' },
            playlist: toUIPlaylist(playlist)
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
/* The profile picker on the platforms tab: a select and its buttons on one row */
.at-profile { width: 400px; }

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
    background: var(--bg-0);
}
.at-run-inner {
    max-width: 780px;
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
    background: var(--bg-0);
}
/* The page's own background, as in every other tool (its cards stand out on it) */
.at-stepper,
.q-stepper__step-inner {
    background: var(--bg-0);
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