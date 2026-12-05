
<template>
<div class='text-center'>

    <!-- Path -->
    <div v-if='!manualTag && !tagsOnly'>
        <div class='text-subtitle2 text-bold text-primary'>{{ t('at.selectInput') }}</div>
        <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('renamer.ioHint') }}</div>
        <div class='row justify-center input' style='max-width: 725px; margin: auto;'>
            <div class='col-1'></div>
            <q-input filled class='col-10' :label='t("at.path")' v-model='$1t.config.value.path'>
                <template v-slot:append>
                    <q-btn round dense flat icon='mdi-open-in-app' class='text-grey-4' @click='browse'></q-btn>
                </template>
            </q-input>
    
            <div class='col-1'>
                <q-icon name='mdi-help-circle-outline text-grey-6' class='path-tooltip q-mx-sm q-pt-md q-mt-xs'>
                    <q-tooltip>{{ t('at.subfoldersIncluded') }}</q-tooltip>
                </q-icon>
            </div>
        </div>
    
        <!-- Drag and drop -->
        <div class='row justify-center input' style='max-width: 725px; margin: auto;'>
            <div class='col-1'></div>
            <PlaylistDropZone 
                :value='$1t.autoTaggerPlaylist'
                @update:model-value='(p) => $1t.autoTaggerPlaylist.value = p'
                class='q-my-sm q-pt-md q-pb-lg col-10'            
            ></PlaylistDropZone>
                    
            <div class='col-1'>
                <q-icon name='mdi-help-circle-outline text-grey-6' class='playlist-tooltip q-mx-sm q-mt-xl q-pt-sm'>
                    <q-tooltip>{{ t('at.playlistExt') }}</q-tooltip>
                </q-icon>
            </div>
        </div>

        <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 16px;"' inset color="dark"/>
    </div>
    
    <!-- Tags -->

    <div class='text-subtitle2 q-mt-lg text-primary text-bold' :style='tagsOnly ? "margin-top: 8px;" : "margin-top: 35px;"'>{{ t('at.selectTags') }}</div>
    <div class='text-subtitle2 q-mb-sm text-grey-6'>{{ t('at.selectTagsHint') }}</div>
    
    <div class='q-pt-xs q-mb-md' :style='"max-width: 550px; margin: auto;"'>
        <div class='row justify-between tags wrap' :class='{"q-ml-md": manualTag || tagsOnly, "q-ml-xl": !manualTag && !tagsOnly}'>

            <!-- All tags -->
            <div v-for='tag in SUPPORTED_TAGS' :key='tag.tag'>
                <q-checkbox 
                    :disable='!isSupported(tag.tag)'
                    class='tag checkbox text-grey-4' 
                    :label='t("at.tag." + tag.tag)'
                    :model-value='$1t.config.value.tags.includes(tag.tag)'
                    @update:model-value="toggleTag(tag.tag)"
                >
                    <q-icon v-if='tag.tooltip' name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs mt-n2' >
                        <q-tooltip>{{ t("at.tagTip." + tag.tag) }}</q-tooltip>
                    </q-icon>
                </q-checkbox>
            </div>

        </div>
    </div>

    <!-- Convenience toggles -->
    <div class='row justify-center q-mb-xs'>
        <q-btn unelevated dense color='primary' class='rounded-borders q-mx-sm q-px-sm q-mt-md text-black text-weight-medium text-caption' @click='toggleTags("enableAll")'>{{ t('at.enableAll') }}</q-btn>
        <q-btn unelevated dense color='primary' class='rounded-borders q-mx-sm q-px-sm q-mt-md text-black text-weight-medium text-caption' @click='toggleTags("disableAll")'>{{ t('at.disableAll') }}</q-btn>
        <q-btn unelevated dense color='primary' class='rounded-borders q-mx-sm q-px-sm q-mt-md text-black text-weight-medium text-caption' @click='toggleTags("toggle")'>{{ t('at.toggleTags') }}</q-btn>
    </div>
    <br>
</div>
</template>

<script lang='ts' setup>
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { SUPPORTED_TAGS, SupportedTag } from '../scripts/autotagger';
import PlaylistDropZone from './PlaylistDropZone.vue';


const $1t = get1t();
const { t } = useI18n();
const { manualTag, tagsOnly } = defineProps({
    manualTag: { type: Boolean, default: false },
    tagsOnly: { type: Boolean, default: false }
});

function browse() {
    $1t.browse('at', $1t.config.value.path);
}

/// Check if tag is supported on selected platforms
function isSupported(tag: SupportedTag) {
    if (tag == SupportedTag.MetaTags) return true;
    return ($1t.info.value.platforms.find(p => $1t.config.value.platforms.includes(p.platform.id) && p.supportedTags.includes(tag))) != null;
}

/// Toggle tag on and off
function toggleTag(tag: SupportedTag) {
    let i = $1t.config.value.tags.indexOf(tag)
    if (i == -1) {
        $1t.config.value.tags.push(tag);
        return
    }
    $1t.config.value.tags.splice(i, 1);
}

/// Enable/Disable/Toggle all tags
function toggleTags(mode: string) {
    switch (mode) {
        case 'enableAll':
            $1t.config.value.tags = SUPPORTED_TAGS.map(t => t.tag);
            break;
        case 'disableAll':
            $1t.config.value.tags.length = 0;
            break;
        case 'toggle':
            $1t.config.value.tags = SUPPORTED_TAGS.map(t => t.tag).filter(t => !$1t.config.value.tags.includes(t));
            break;
    }
}

</script>

<style lang='scss'>
.path {
    min-width: 80%;
}
.flex-break {
    height: 0 !important;
    flex: 1 0 100% !important;
    flex-basis: 100% !important;
}
.tag {
    width: 164px;
}
.tags {
    max-width: 40vw !important;
}
.doc-link {
    color: var(--q-color-primary);
}

.doc-link:hover {
    color: #f0f0f0;    
}

.q-checkbox[aria-disabled=true] {
    color: #666666 !important;
    .q-checkbox__bg {
        opacity: 0.4 !important;
    }
}

.mt-n2 {
    margin-top: -2px;
}

.keybind-icon {
    padding: 4px;
    border-radius: var(--radius-sm);
    background: #262828;
    margin-bottom: 4px;
    margin-left: 4px;
}
</style>