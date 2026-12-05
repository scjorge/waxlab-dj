<template>
<q-dialog v-model='show' persistent>
<q-card style='min-width: 650px; min-height: 50vh;' class='q-pa-lg'>

    <!-- Title -->
    <q-card-section>
        <div class='text-subtitle2 q-mb-xs text-bold text-center text-primary text-uppercase'>{{ t('mt.title') }}</div>
        <div class='monospace text-subtitle2 text-grey-6 text-center'>{{ path }}</div>
    </q-card-section>

    <!-- Body -->
    <q-card-section>
        <div class='manualtag-results bg-dark q-pt-md'>

            <!-- Results list -->
            <q-list v-if='$1t.manualTag.value.busy || $1t.manualTag.value.done'>

                <!-- Search / Shazam status banner -->
                <div class='q-px-md q-pb-sm'>
                    <div
                        v-if='$1t.manualTag.value.busy && !$1t.manualTag.value.info'
                        class='row items-center justify-center q-pa-sm rounded-borders'
                        style='background: rgba(0, 136, 255, 0.12); border: 1px solid rgba(0, 136, 255, 0.35);'
                    >
                        <img v-if='$1t.config.value.enableShazam' width='18' height='18' class='q-mr-sm' src='../assets/shazam_icon.svg' svg-inline />
                        <q-spinner size='16px' color='primary' class='q-mr-sm' />
                        <span class='text-caption text-weight-medium text-white'>
                            {{
                                $1t.config.value.enableShazam && $1t.config.value.forceShazam
                                    ? t('mt.identifying')
                                    : ($1t.config.value.enableShazam
                                        ? t('mt.readingFallback')
                                        : t('mt.reading'))
                            }}
                        </span>
                    </div>

                    <div
                        v-else-if='$1t.manualTag.value.info'
                        class='row items-center justify-between q-pa-sm rounded-borders'
                        :style='$1t.manualTag.value.info.usedShazam
                            ? "background: rgba(0, 136, 255, 0.14); border: 1px solid rgba(0, 136, 255, 0.45);"
                            : "background: rgba(255, 255, 255, 0.04); border: 1px solid rgba(255, 255, 255, 0.1);"'
                    >
                        <div class='row items-center no-wrap'>
                            <img v-if='$1t.manualTag.value.info.usedShazam' width='18' height='18' class='q-mr-sm' src='../assets/shazam_icon.svg' svg-inline />
                            <q-icon v-else name='mdi-tag-outline' size='18px' color='grey-4' class='q-mr-sm' />
                            <div class='text-caption'>
                                <span v-if='$1t.manualTag.value.info.usedShazam' class='text-weight-bold text-light-blue-3'>
                                    {{ t('mt.viaShazam') }}
                                </span>
                                <span v-else-if='$1t.manualTag.value.info.shazamError' class='text-weight-medium text-amber-4'>
                                    {{ t('mt.shazamNoMatch', { error: $1t.manualTag.value.info.shazamError }) }}
                                </span>
                                <span v-else class='text-weight-medium text-grey-4'>
                                    {{ t('mt.byTags') }}
                                </span>
                                <span class='text-white q-ml-xs'>
                                    {{ $1t.manualTag.value.info.artists.join(', ') }} - {{ $1t.manualTag.value.info.title }}
                                </span>
                                <span
                                    v-if='!$1t.manualTag.value.info.usedShazam && !$1t.manualTag.value.info.shazamError && $1t.manualTag.value.info.shazamEnabled'
                                    class='text-grey-5 q-ml-xs'
                                >
                                    {{ t('mt.fallbackNotNeeded') }}
                                </span>
                            </div>
                        </div>
                        <q-badge v-if='$1t.manualTag.value.info.usedShazam' color='blue-8' text-color='white' class='q-ml-sm'>Shazam</q-badge>
                    </div>
                </div>

                <!-- Empty results -->
                <div v-if='$1t.manualTag.value.done && $1t.manualTag.value.matches.length == 0' class='text-center'>
                    <div class='text-h6 text-grey-4 q-mt-md'>{{ t('mt.noResults') }}</div>
                    <div class='text-subtitle2 text-grey-6 q-mt-md'>{{ t('mt.tryMore') }} <q-badge outline color='grey-8'><span class='text-uppercase text-grey-4'>{{ fieldLabel('title') }}</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-4'>{{ fieldLabel('artist') }}</span></q-badge></div>
                </div>

                <!-- Matches -->
                <q-item v-for='(match, i) in $1t.manualTag.value.matches' :key='i'>
                    <q-item-section avatar>
                        <div class='row items-center'>
                            <div>
                                <div class='q-pr-sm'>
                                    <q-checkbox
                                        :model-value="selected.includes(match)"
                                        @update:model-value="(v: any) => toggleMatch(match)"
                                    ></q-checkbox>
                                </div>
                                <!-- Preview play/stop -->
                                <q-btn
                                    v-if='(match.track as any).custom?.preview_url'
                                    :icon='playingPreviewUrl == (match.track as any).custom.preview_url ? "mdi-stop" : "mdi-play"'
                                    flat
                                    round
                                    size='sm'
                                    color='primary'
                                    style='margin-left: var(--space-2);'
                                    @click='togglePreview((match.track as any).custom.preview_url)'
                                >
                                    <q-tooltip>{{ playingPreviewUrl == (match.track as any).custom.preview_url ? t('mt.stopPreview') : t('mt.playPreview') }}</q-tooltip>
                                </q-btn>
                                <!-- Open URL -->
                                <q-btn 
                                    icon='mdi-open-in-new' 
                                    flat 
                                    round 
                                    size='sm' 
                                    color='grey-7'
                                    style='margin-left: var(--space-2);'
                                    @click='$1t.url(match.track.url)'                                    
                                    v-if='match.track.url'
                                ></q-btn>
                            </div>
                            <q-img 
                                width='48px' 
                                height='48px'
                                :src='match.track.thumbnail ?? match.track.art ?? undefined'
                                :placeholder-src="PLACEHOLDER_IMG"
                            ></q-img>
                        </div>
                    </q-item-section>
                    <q-item-section>
                        <q-item-label overline class='text-grey-4'>
                            <img v-if='match.track.platform == "shazam"' width='13' height='13' class='q-mr-xs' style='vertical-align: -2px;' src='../assets/shazam_icon.svg' svg-inline />
                            <span>{{ match.track.platform.toUpperCase() }}</span>
                            <span class='q-px-sm' :class='accuracyColor(match.accuracy)'><span class='text-subtitle3'>{{ (match.accuracy * 100.0).toFixed(2) }}%</span></span>
                            <span v-if='match.reason != "fuzzy"'>{{ match.reason.toUpperCase() }}</span>
                        </q-item-label>
                        <q-item-label class='title-span text-grey-6 text-weight-medium'>{{ match.track.artists.join(", ") }}
                            <span class='text-grey-4 text-weight-medium'> {{ match.track.title }}</span>
                            <span class='text-grey-4' v-if='match.track.version'> ({{ match.track.version }})</span>
                        </q-item-label>
                        <q-item-label class='text-grey-6' v-if='match.track.album'><q-badge  outline color='grey-9'><span class='text-uppercase text-grey-6'>{{ fieldLabel('album') }}</span></q-badge> <span class='text-caption text-weight-medium text-grey-5'>{{ match.track.album }}</span></q-item-label>
                        <q-item-label class='text-grey-6'>
                            <span v-if='match.track.genres.length > 0'>
                                <q-badge outline color='grey-9' class='q-mr-xs'><span class='text-uppercase text-grey-6'>{{ fieldLabel('genre') }}</span></q-badge>
                                <span class='text-caption text-weight-bold text-grey-4'>{{ match.track.genres.join(", ") }}</span>
                            </span>
                            <span v-if='match.track.bpm'>
                                <q-badge outline color='grey-9' class='q-mx-xs'><span class='text-uppercase text-grey-6'>BPM</span></q-badge>
                                <span class='text-caption monospace text-weight-medium text-grey-4'>{{ formatBpm(match.track.bpm) }}</span>
                            </span>
                            <span v-if='match.track.key'>
                                <q-badge outline color='grey-9' class='q-mx-xs'><span class='text-uppercase text-grey-6'>{{ fieldLabel('key') }}</span></q-badge>
                                <span class='text-caption monospace text-weight-medium' :style='keyColor(match.track.key)'>{{ match.track.key }}</span>
                            </span>
                            <br>
                            <span v-if='match.track.release_date || (match.track as any).release_year'>
                                <q-badge outline color='grey-9' class='q-mr-xs'><span class='text-uppercase text-grey-6'>{{ fieldLabel('releaseDate') }}</span></q-badge>
                                <span class='text-caption monospace text-weight-medium text-grey-4'>{{ match.track.release_date ?? (match.track as any).release_year }}</span>
                            </span>
                        </q-item-label>
                    </q-item-section>
                </q-item>
            </q-list>

            <!-- Config -->
            <div v-else>
                <div class='q-mt-md text-subtitle2 text-bold text-center text-primary text-uppercase'>{{ t('mt.platforms') }}</div>
                <autotagger-platforms dense></autotagger-platforms>
                <div class='q-px-md q-mb-md'>
                    <q-card flat class='bg-darker q-px-md q-py-sm' style='border: 1px solid rgba(0, 136, 255, 0.35); border-radius: var(--radius-md);'>
                        <div class='row items-center justify-between no-wrap'>
                            <div class='row items-center no-wrap'>
                                <img width='22' height='22' class='q-mr-sm' src='../assets/shazam_icon.svg' svg-inline />
                                <div>
                                    <div class='text-subtitle2 text-bold text-white'>
                                        {{ t('mt.identify') }}
                                        <q-badge v-if='$1t.config.value.enableShazam' color='primary' text-color='black' class='q-ml-xs text-bold'>{{ t('common.on') }}</q-badge>
                                    </div>
                                    <div class='text-caption text-grey-5'>
                                        {{ t('mt.identifyDesc') }}
                                    </div>
                                </div>
                            </div>
                            <div class='row items-center no-wrap q-ml-sm'>
                                <q-toggle
                                    v-model='$1t.config.value.forceShazam'
                                    v-if='$1t.config.value.enableShazam'
                                    color='primary'
                                    :label='t("mt.force")'
                                    left-label
                                    class='q-mr-sm text-grey-3'
                                />
                                <q-toggle v-model='$1t.config.value.enableShazam' color='primary' />
                            </div>
                        </div>
                    </q-card>
                </div>
                <autotagger-tags manual-tag></autotagger-tags>
                <autotagger-platform-specific class='q-mt-lg q-px-lg'></autotagger-platform-specific>
            </div>

        </div>

        <!-- Errors -->
        <div v-if='$1t.manualTag.value.errors.length > 0' class='text-center text-red text-body2 q-pt-sm clickable' @click='errorList = true'>
            {{ t('mt.someFailed') }} <u>{{ t('mt.seeDetails') }}</u>
        </div>

    </q-card-section>

    <!-- Actions -->    
    <q-card-section class='row'>
        <q-space></q-space>
        <!-- Cancel / close -->
        <div class='q-px-sm'>
            <q-btn flat color='red' @click='exit' v-if='!saving'>{{ t('common.close') }}</q-btn>
        </div>
        <!-- Start tagging -->
        <div class='q-px-sm' v-if='!$1t.manualTag.value.done'>
            <q-btn 
                flat 
                color='primary' 
                @click='start' 
                :disable='$1t.manualTag.value.busy && !$1t.manualTag.value.done' 
                :loading='$1t.manualTag.value.busy'
            >{{ t('common.start') }}</q-btn>
        </div>
        <!-- Apply -->
        <div class='q-px-sm' v-if='selected.length > 0'>
            <q-btn 
                flat 
                color='primary' 
                @click='apply'
                :disable='saving'
                :loading='saving'
            >{{ t('common.apply') }}</q-btn>
        </div>

    </q-card-section>

</q-card>
</q-dialog>

<!-- Error list -->
<q-dialog v-model='errorList'>
<q-card style='min-width: 420px;'>
    <!-- Title -->
    <q-card-section>
        <div class='q-mt-md text-subtitle2 text-bold text-center text-red text-uppercase'>{{ t('mt.errors') }}</div>
    </q-card-section>

    <!-- Errors -->
    <q-card-section>
        <div v-for='(error, ei) in $1t.manualTag.value.errors' :key='ei' class='text-subtitle2'>
            <span class="text-grey-5"><span class='text-grey-4 monospace'>{{ error.platform.toUpperCase() }}</span>: {{ error.error }}</span>
        </div>
    </q-card-section>

    <!-- Hide -->
    <q-card-section class='row'>
        <q-space></q-space>
        <q-btn flat color='red' @click='errorList = false'>{{ t('common.close') }}</q-btn>
    </q-card-section>

</q-card>
</q-dialog>


</template>

<script lang='ts' setup>
import { ref, toRefs, watch } from 'vue';
import { formatBpm } from '../scripts/utils';
import { TrackMatch } from '../scripts/manualtag';
import { get1t } from '../scripts/onetagger';
import { AutotaggerConfig } from '../scripts/autotagger';
import { useQuasar } from 'quasar';
import { useI18n, fieldLabel, translateError } from '../scripts/i18n';
import AutotaggerPlatforms from './AutotaggerPlatforms.vue';
import AutotaggerTags from './AutotaggerTags.vue';
import AutotaggerPlatformSpecific from './AutotaggerPlatformSpecific.vue';
import { PLACEHOLDER_IMG, keyColor } from '../scripts/quicktag';

const $q = useQuasar();
const $1t = get1t();
const { t } = useI18n();
const show = ref(false);
const emit = defineEmits(['exit']);
const props = defineProps({
    path: { type: String, required: false }
});
const { path } = toRefs(props);
const saving = ref(false);
const selected = ref<TrackMatch[]>([]);
const errorList = ref(false);
let cachedConfig = {};
const playingPreviewUrl = ref<string | undefined>(undefined);
let previewAudio: HTMLAudioElement | undefined;

function stopPreview() {
    if (previewAudio) {
        previewAudio.pause();
        previewAudio.src = '';
        previewAudio = undefined;
    }
    playingPreviewUrl.value = undefined;
}

function togglePreview(url: string) {
    if (playingPreviewUrl.value === url) {
        stopPreview();
        return;
    }
    stopPreview();
    if ($1t.player.value.playing) {
        $1t.player.value.pause();
    }
    previewAudio = new Audio(url);
    previewAudio.volume = $1t.player.value.volume ?? 0.5;
    previewAudio.addEventListener('ended', () => stopPreview());
    previewAudio.addEventListener('error', () => stopPreview());
    previewAudio.play().catch(() => stopPreview());
    playingPreviewUrl.value = url;
}

/// Start manual tagger
function start() {
    stopPreview();
    $1t.manualTag.value.reset();

    // Generate config
    let config = JSON.parse(JSON.stringify($1t.config.value));
    config.path = '';
    if ($1t.spotify.value.clientId && $1t.spotify.value.clientSecret) {
        config.spotify = {
            clientId: $1t.spotify.value.clientId,
            clientSecret: $1t.spotify.value.clientSecret,
        }
    }
    cachedConfig = config;

    // Start
    $1t.manualTag.value.tagTrack(path!.value!, config);
}

/// Add or remove match
function toggleMatch(match: TrackMatch) {
    let i = selected.value.indexOf(match);
    if (i != -1) {
        selected.value.splice(i, 1);
        return;
    }
    selected.value.push(match);
}

/// Exit manual tagger
function exit() {
    stopPreview();
    $1t.manualTag.value.reset();
    selected.value = [];
    saving.value = false;
    show.value = false;
    emit('exit');
}

/// Get accuracy color
function accuracyColor(acc: number) {
    if (acc == 1.0) return 'text-green';
    if (acc > 0.85) return 'text-yellow';
    return 'text-red';
}

/// Apply the matches
async function apply() {
    saving.value = true;
    let response: any = await $1t.manualTag.value.apply(selected.value, path!.value!, cachedConfig as AutotaggerConfig);
    // All ok
    if (response.status == 'ok') {
        $q.notify({
            message: t('mt.saved'),
            timeout: 3000,
            position: 'top-right'
        });
    // Show error
    } else {
        await new Promise((r, _) => {
            $q.dialog({
                title: t('mt.saveFailed'),
                message: translateError(response.error),
                ok: true,
                cancel: false
            })
            .onOk(() => r(true));
        });
    }

    exit();
}

// Show / Hide
watch(path!, () => {
    // to bool
    show.value = !!(path!.value);
});


</script>

<style lang='scss' scoped>
.manualtag-results {
    min-height: 50vh;
    height: 50vh;
    overflow-y: scroll;
    overflow-x: hidden;
    border-radius: var(--radius-md);
    background-color: #99999910 !important
}
.keybind-icon {
    padding: 4px;
    border-radius: var(--radius-sm);
    background: #262828;
    margin-bottom: 4px;
    margin-left: 4px;
}
</style>