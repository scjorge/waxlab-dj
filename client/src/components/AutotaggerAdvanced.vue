<template>
<div class='text-left q-pt-xs' style='max-width: 450px; margin:auto;'>
    <q-list>
        <!-- Overwrite tags -->
        <AdvancedSettingsToggle 
            :label='t("at.adv.overwrite")'
            :tooltip='t("at.adv.overwriteTip")'
            v-model='$1t.config.value.overwrite'
        ></AdvancedSettingsToggle>

        <!-- Overwrite select -->
        <div v-if='!$1t.config.value.overwrite' class='q-pb-md'>
            <q-select
                dark
                standout='text-grey-4 bg-dark'
                class='row select q-ma-auto q-mt-xl'
                :model-value='SUPPORTED_TAGS.filter(t => $1t.config.value.overwriteTags.includes(t.tag))'
                @update:model-value='(v) => $1t.config.value.overwriteTags = v.map((v: any)=> v.tag)'
                :options='SUPPORTED_TAGS'
                use-chips
                multiple
                :label='t("at.adv.overwriteSelect")'
            >
                <template v-slot:selected-item='scope'>
                    <q-chip 
                        color='primary' 
                        :label='t("at.tag." + scope.opt.tag)' 
                        class='text-black'
                        removable
                        @remove='scope.removeAtIndex(scope.index)'
                    ></q-chip>
                </template>
                <template v-slot:option='scope'>
                    <q-item v-bind='scope.itemProps'>
                        <q-item-section>
                            <q-item-label>{{ t('at.tag.' + scope.opt.tag) }}</q-item-label>
                        </q-item-section>
                    </q-item>
                </template>
            </q-select>
        </div>

        <AdvancedSettingsToggle 
            label='ID3v2.4'
            :tooltip='t("at.adv.id3v24Tip")'
            v-model='$1t.config.value.id3v24'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.shortTitle")'
            :tooltip='t("at.adv.shortTitleTip")'
            v-model='$1t.config.value.shortTitle'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.albumArtFile")'
            :tooltip='t("at.adv.albumArtFileTip")'
            v-model='$1t.config.value.albumArtFile'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.mergeGenres")'
            :tooltip='t("at.adv.mergeGenresTip")'
            v-model='$1t.config.value.mergeGenres'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.camelot")'
            :tooltip='t("at.adv.camelotTip")'
            v-model='$1t.config.value.camelot'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.matchById")'
            :tooltip='t("at.adv.matchByIdTip")'
            v-model='$1t.config.value.matchById'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.skipTagged")'
            :tooltip='t("at.adv.skipTaggedTip")'
            v-model='$1t.config.value.skipTagged'
        ></AdvancedSettingsToggle>
        
        <AdvancedSettingsToggle 
            :label='t("at.adv.includeSubfolders")'
            :tooltip='t("at.adv.includeSubfoldersTip")'
            v-model='$1t.config.value.includeSubfolders'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.onlyYear")'
            :tooltip='t("at.adv.onlyYearTip")'
            v-model='$1t.config.value.onlyYear'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.multiplatform")'
            :tooltip='t("at.adv.multiplatformTip")'
            v-model='$1t.config.value.multiplatform'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.removeCovers")'
            :tooltip='t("at.adv.removeCoversTip")'
            v-model='$1t.config.value.removeAllCovers'
        ></AdvancedSettingsToggle>

        <!-- Parse meta from filename -->
        <AdvancedSettingsToggle 
            :label='t("at.adv.parseFilename")'
            :tooltip='t("at.adv.parseFilenameTip")'
            v-model='$1t.config.value.parseFilename'
        ></AdvancedSettingsToggle>
        <div v-if='$1t.config.value.parseFilename'>
            <q-input
                v-model='$1t.config.value.filenameTemplate'
                filled
                :label='t("at.adv.filenameScheme")'
                class='input q-mb-sm' 
            ></q-input>
        </div>

        <!-- Move files -->
        <AdvancedSettingsToggle
            :label='t("at.adv.moveSuccess")'
            v-model='$1t.config.value.moveSuccess'
        ></AdvancedSettingsToggle>
        <div v-if='$1t.config.value.moveSuccess'>
            <q-input
                v-model='$1t.config.value.moveSuccessPath'
                filled
                :label='t("at.adv.targetFolder")'
                class='input q-mb-sm' 
            ></q-input>
        </div>
        <AdvancedSettingsToggle
            :label='t("at.adv.moveFailed")'
            v-model='$1t.config.value.moveFailed'
        ></AdvancedSettingsToggle>
        <div v-if='$1t.config.value.moveFailed'>
            <q-input
                v-model='$1t.config.value.moveFailedPath'
                filled
                :label='t("at.adv.targetFolder")'
                class='input q-mb-sm' 
            ></q-input>
        </div>

        <AdvancedSettingsToggle 
            :label='t("at.adv.writeLrc")'
            :tooltip='t("at.adv.writeLrcTip")'
            v-model='$1t.config.value.writeLrc'
        ></AdvancedSettingsToggle>
        <AdvancedSettingsToggle 
            :label='t("at.adv.enhancedLrc")'
            :tooltip='t("at.adv.enhancedLrcTip")'
            v-if='$1t.config.value.writeLrc'
            v-model='$1t.config.value.enhancedLrc'
        ></AdvancedSettingsToggle>

        <AdvancedSettingsToggle 
            :label='t("at.adv.capitalizeGenres")'
            :tooltip='t("at.adv.capitalizeGenresTip")'
            v-model='$1t.config.value.capitalizeGenres'
        ></AdvancedSettingsToggle>

        <!-- Album Tagging -->
        <AdvancedSettingsToggle
            :label='t("at.adv.albumTagging")'
            :tooltip='t("at.adv.albumTaggingTip")'
            v-model='$1t.config.value.albumTagging'
        ></AdvancedSettingsToggle>
        <div class='row justify-center items-center q-px-md' v-if='$1t.config.value.albumTagging'>
            <div class='q-pb-lg'>{{ t('at.adv.albumTaggingRatio') }} </div>
            <q-slider
                class='q-mt-sm'
                :min='0.0'
                :max='1.0'
                :step='0.02'
                v-model='$1t.config.value.albumTaggingRatio'
                label
                label-always
                :label-value="`${Math.round($1t.config.value.albumTaggingRatio  * 100)}%`"
            ></q-slider>
        </div>

        <!-- Duration -->   
        <div class='row justify-center items-center q-px-md'>
            <div>{{ t('at.adv.matchDuration') }}</div>
            <div class='text-grey-6 q-ml-sm'>
                <q-icon name='mdi-alert-circle-outline' class='q-mb-xs'></q-icon>
                {{ t('at.adv.warningStrict') }}
            </div>
            <q-space></q-space>
            <q-toggle v-model='$1t.config.value.matchDuration'></q-toggle>
        </div>

    </q-list>

    <!-- Styles / genres action -->
    <q-separator class='q-mx-auto q-mt-md custom-sep-advanced' :style='"margin-top: 21px;"' inset color="dark"/>
    <div class='text-subtitle2 text-center text-bold text-primary q-mt-lg' :style='"margin-top: 35px;"'>
        {{ t('at.adv.genresStyles') }}
        <div class='text-subtitle2 q-mb-md text-grey-6'>
            {{ t('at.adv.genresStylesDesc') }}
        </div>        
        
        <!-- Styles -->
        <q-select
            dark
            standout='text-grey-4 bg-dark'
            v-model='$1t.config.value.stylesOptions'
            :options='stylesOptions'
            emit-value
            map-options
            class='select'
            :label='t("at.adv.genresStylesTag")'
            style='margin-bottom: 40px;'
            popup-content-class='no-shadow'
        ></q-select>
        <!-- Styles custom tag -->
        <div v-if='$1t.config.value.stylesOptions == "customTag"'>
            <TagFields v-model='$1t.config.value.stylesCustomTag' class='q-mb-md'></TagFields>
        </div>
    </div>


    <!-- Multiple matches ordering -->
    <q-separator class='q-mx-auto q-mb-xl custom-sep-advanced' :style='"margin-top: 21px;"' inset color="dark"/>
    
    <q-select 
        dark
        standout='text-grey-4 bg-dark'
        class='row select q-ma-auto' :style='"margin-top: -8px;"'
        v-model='$1t.config.value.multipleMatches' 
        :options='multipleMatches'
        emit-value
        map-options
        :label='t("at.adv.multipleMatches")'
        popup-content-class='no-shadow'
    ></q-select>    

    
    <!-- Strictness -->
    <div class='row justify-center q-mt-lg' style='max-width: 550px;'>
        <q-slider 
            v-model='$1t.config.value.strictness' 
            :min='0.0' 
            :max='1.0' 
            :step='0.05' 
            label 
            label-always
            class='slider q-mt-xl q-my-sm q-pb-lg col-10'
            label-text-color='black'
            :label-value='t("at.adv.strictness") + ": " + Math.round($1t.config.value.strictness*100) + "%"'
        >
        </q-slider>
        <q-icon name='mdi-help-circle-outline text-grey-6' class='q-pt-md q-mx-sm slider-tooltip'>
            <q-tooltip>
                {{ t('at.adv.strictnessTip') }}
            </q-tooltip>
        </q-icon>
    </div>

    <!-- Threads -->
    <div class='row justify-center' style='max-width: 550px;'>
        <q-slider 
            v-model='$1t.config.value.threads' 
            :min='1' 
            :max='24' 
            :step='1' 
            label 
            label-always
            class='slider q-mt-xl q-my-sm q-pb-lg col-10'
            label-text-color='black'
            :label-value='t("at.adv.searchThreads") + ": " + $1t.config.value.threads'
        ></q-slider>
        <q-icon name='mdi-help-circle-outline text-grey-6' class='q-pt-md q-mx-sm slider-tooltip'>
            <q-tooltip>{{ t('at.adv.searchThreadsTip') }}</q-tooltip>
        </q-icon>
    </div>

    <!-- Title cleanup regex -->
    <q-input
        v-model='$1t.config.value.titleRegex'
        filled 
        :label='t("at.adv.titleRegex")'
        class='input'
    ></q-input>

    <!-- Cover filename -->
    <q-input
        v-model='$1t.config.value.coverFilename' 
        filled 
        :label='t("at.adv.coverFilename")'
        class='input monospace'
    ></q-input>

    
    <div class='row justify-center q-mt-sm' v-if='$1t.config.value.matchDuration'>
        <q-slider
            v-model='$1t.config.value.maxDurationDifference'
            :min='1'
            :max='60'
            :step='1'
            label
            label-always
            class='slider q-mt-lg'
            label-text-color='black'
            :label-value='t("at.adv.maxDurationDiff") + ": " + $1t.config.value.maxDurationDifference + "s"'
        ></q-slider>
    </div>
    <br>

    

    <!-- Separators -->
    <q-separator class='q-mx-auto q-mt-md custom-sep-advanced' :style='"margin-top: 8px;"' inset color="dark"/>
    <div class='text-subtitle2 text-center text-bold text-primary q-mt-lg q-mb-sm' :style='"margin-top: 35px;"'>{{ t('at.adv.separators') }}</div>
    <div class='row q-pb-md q-mt-sm justify-center half-width'>
        <Separators v-model='$1t.config.value.separators'></Separators>
    </div>

    <!-- Track number padding -->
    
    <div class='text-subtitle2 text-center text-bold text-primary' style='margin-top: var(--space-2);'>{{ t('at.adv.tagOptions') }}</div>
    <div class='row q-pb-xs justify-center half-width'>
        <q-input 
            v-model.number='$1t.config.value.trackNumberLeadingZeroes' 
            filled 
            type='number'
            :label='t("at.adv.trackLeadingZeroes")'
            class='input'
        ></q-input>
    </div>

    <!-- ID3 Lang -->
    <div class='row q-pb-xs justify-center half-width'>
        <q-input :labelStyle="{ fontSize: '10px' }"
            v-model='$1t.config.value.id3CommLang' 
            filled 
            :label='t("at.adv.id3CommLang")'            
            class='input'
            :rules="[val => !val || val.length == 3]"
        ></q-input>
    </div>
    
    <q-separator class='q-mx-auto q-mb-lg custom-sep-advanced' style='margin-top: var(--space-5);' inset color="dark"/>

    <!-- Command -->
    <div class='text-subtitle2 text-center text-bold text-primary q-mt-lg' style='margin-top: 35px;'>
        {{ t('at.adv.executeCommand') }}
        <q-icon name='mdi-help-circle-outline text-grey-6' class='q-mx-sm q-mb-xs'>
            <q-tooltip>
                {{ t('at.adv.executeCommandTip') }}
            </q-tooltip>
        </q-icon>
    </div>
    <q-input :label='t("at.adv.executeCommandLabel")' filled class='row input q-py-sm justify-center' style='max-width: 526px; margin: auto;' v-model='$1t.config.value.postCommand'></q-input>
    <br>

    <br>
</div>
</template>

<script lang='ts' setup>
import { computed, onMounted } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { FrameName } from '../scripts/utils';

import Separators from './Separators.vue';
import AdvancedSettingsToggle from './AdvancedSettingsToggle.vue';
import TagFields from './TagFields.vue';
import { SUPPORTED_TAGS, SupportedTag } from '../scripts/autotagger';

const $1t = get1t();
const { t } = useI18n();
const multipleMatches = computed(() => [
    { label: t('at.adv.matchDefault'), value: 'Default' },
    { label: t('at.adv.matchOldest'), value: 'Oldest' },
    { label: t('at.adv.matchNewest'), value: 'Newest' },
]);
const stylesOptions = computed(() => [
    { label: t('at.adv.styleDefault'), value: 'default' },
    { label: t('at.adv.styleOnlyGenres'), value: 'onlyGenres' },
    { label: t('at.adv.styleOnlyStyles'), value: 'onlyStyles' },
    { label: t('at.adv.styleMergeGenres'), value: 'mergeToGenres' },
    { label: t('at.adv.styleMergeStyles'), value: 'mergeToStyles' },
    { label: t('at.adv.styleStylesToGenre'), value: 'stylesToGenre' },
    { label: t('at.adv.styleGenresToStyle'), value: 'genresToStyle' },
    { label: t('at.adv.styleCustomTag'), value: 'customTag' },
]);

onMounted(() => {
    // In case of null because of update
    if (!$1t.config.value.stylesCustomTag)
        $1t.config.value.stylesCustomTag = FrameName.same('STYLE');
});
</script>

<style>
.slider-tooltip {
    margin-top: 36px;
}

.half-width {
    max-width: 50vw;
}
</style>

<style scoped>
.list {
    width: 36%; 
    margin-left: 32%; 
    text-align: left;
}

.custom-sep-advanced {
    min-width: 600px;
    margin-left: -75px;    
}
</style>