<template>
<div class='text-center'>

    <!-- Platforms -->
    <div v-for='(platform, i) in platforms' :key='"p"+i' class='q-mb-md'>
        <div class='text-subtitle2 text-bold text-uppercase text-grey-4' style='margin-top: var(--space-1); margin-bottom: calc(-1 * var(--space-5))'>{{platform.name}}</div>

        <!-- Custom options -->
        <div v-for='(option, j) in platform.customOptions.options' :key='i+"o"+j' class='q-mt-lg'>

            <!-- Slider -->
            <div v-if='option.value.type == "number"'>
                <q-chip text-color='black' color='primary'>
                    {{optionLabel(platform.id, option)}}: {{$1t.config.value.custom[platform.id][option.id]}}
                    <q-tooltip v-if='optionTooltip(platform.id, option)'>
                        {{optionTooltip(platform.id, option)}}
                    </q-tooltip>
                </q-chip>
                <div class='row justify-center' style='margin-bottom: calc(-1 * var(--space-4))'>
                    <q-slider
                        label-text-color='black'
                        v-model='$1t.config.value.custom[platform.id][option.id]'
                        :min='option.value.min'
                        :max='option.value.max'
                        :step='option.value.step'
                        label
                        class='slider col-10'
                    ></q-slider>
                </div>
            </div>

            <!-- Custom tag type -->
            <div v-if='option.value.type == "tag"'>
                <div class='text-body1'>{{optionLabel(platform.id, option)}}</div>
                <TagFields v-model='$1t.config.value.custom[platform.id][option.id]' class='input'></TagFields>
            </div>

            <!-- Select -->
            <div v-if='option.value.type == "option"'>
                <div class='text-subtitle2 text-grey-6 q-mb-md' v-if='optionTooltip(platform.id, option)'>
                    {{optionTooltip(platform.id, option)}}
                </div>
                <q-select
                    dark
                    standout='text-grey-4 bg-dark'
                    v-model='$1t.config.value.custom[platform.id][option.id]'
                    :options='option.value.values'
                    class='select'
                    :label='optionLabel(platform.id, option)'
                    popup-content-class='no-shadow'
                ></q-select>
            </div>

            <!-- Input -->
            <div v-if='option.value.type == "string"'>
                <div class='text-subtitle2 text-grey-6 q-mb-sm' v-if='optionTooltip(platform.id, option)' v-html='optionTooltip(platform.id, option)'></div>
                <q-input
                    dark
                    standout='text-grey-4 bg-dark'
                    v-model='$1t.config.value.custom[platform.id][option.id]'
                    class='input' 
                    :label='optionLabel(platform.id, option)'
                    :type='option.value.hidden ? "password" : "text"'
                ></q-input>
            </div>

            <!-- Switch -->
            <div v-if='option.value.type == "boolean"'>
                <div>
                    <q-toggle 
                        style='margin-bottom: calc(-1 * var(--space-4));' 
                        v-model='$1t.config.value.custom[platform.id][option.id]' 
                        :label='optionLabel(platform.id, option)'
                    ><q-tooltip v-if='optionTooltip(platform.id, option)'>{{optionTooltip(platform.id, option)}}</q-tooltip><br></q-toggle>
                </div>
            </div>

            <!-- Button -->
            <div v-if='option.value.type == "button"'>
                <div>
                    <div class='text-subtitle2 text-grey-6 q-mb-md' v-if='optionTooltip(platform.id, option)' v-html='optionTooltip(platform.id, option)'></div>
                    <q-btn color='primary' outline :label='optionLabel(platform.id, option)' @click='$1t.send("configCallback", { platform: platform.id, config: $1t.config.value.custom[platform.id], id: option.id })'></q-btn>
                </div>
            </div>

        </div>

        <!-- Separator -->
        <q-separator class='q-mx-auto wl-section-line' style='margin-bottom: var(--space-7)' inset color="dark"/>
    </div>

    <!-- No settings available -->
    <div v-if='platforms.length == 0'>
        <div class='text-subtitle2 q-my-md text-grey-4' v-if='!$1t.settings.value.autoTaggerSinglePage'>
            {{ t('at.noPlatformSettings') }}
        </div>
    </div>


</div>
</template>

<script lang='ts' setup>
import TagFields from './TagFields.vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { computed } from 'vue';

const $1t = get1t();
const { t } = useI18n();
const platforms = computed(() => $1t.info.value.platforms
    .filter((p) => $1t.config.value.platforms.includes(p.platform.id) && p.platform.customOptions.options.length > 0)
    .map((p) => p.platform));

function optionLabel(platformId: string, option: { id: string, label: string }) {
    const key = `at.opt.${platformId}.${option.id}`;
    const res = t(key);
    return res === key ? option.label : res;
}

function optionTooltip(platformId: string, option: { id: string, tooltip?: string | null }) {
    if (!option.tooltip) return undefined;
    const key = `at.optTip.${platformId}.${option.id}`;
    const res = t(key);
    return res === key ? option.tooltip : res;
}

</script>