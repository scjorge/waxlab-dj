<template>
<q-dialog v-model='open' @hide='close()'>

    <q-card flat class='parent-card bg-dark q-pa-lg'>
        <!-- Header -->
        <q-card-section>            
            <div class='text-subtitle2 text-bold q-mb-sm text-center text-uppercase text-primary'>{{ t('settings.title') }}</div>
            <q-tabs v-model='tab'>
                <q-tab :label='t("settings.tab.quicktag")' class='q-pa-lg' name='quicktag'></q-tab>
                <q-tab :label='t("settings.tab.explorer")' name='explorer'></q-tab>
                <q-tab :label='t("settings.tab.stream")' name='stream'></q-tab>
                <q-tab :label='t("settings.tab.edit")' name='edit'></q-tab>
                <q-tab :label='t("settings.tab.general")' name='advanced'></q-tab>
            </q-tabs>
        </q-card-section>

        <!-- Content -->
        <q-card-section>
            <!-- Quicktag options -->
            <div v-if='tab == "quicktag"'>
                <q-tabs v-model='qtSubTab' dense align='left' active-color='primary' indicator-color='primary' class='text-grey-5 q-mb-md'>
                    <q-tab :label='t("settings.qt.subDefault")' name='default'></q-tab>
                    <q-tab :label='t("settings.qt.subCustom")' name='custom'></q-tab>
                </q-tabs>

                <div v-if='qtSubTab == "default"'>
                <!-- Energy keybinds --> 
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-sm text-center'>{{ t('settings.qt.energy') }}</div>
                <div class='q-mb-sm q-mt-md text-grey-5 text-uppercase text-caption row justify-between'>
                    <span>{{ t('settings.qt.stars') }}</span>
                    <span class='text-grey-5 text-uppercase text-caption'>{{ t('settings.qt.keybinds') }}</span>
                </div>
                <div class='row q-mb-lg'>
                    <div v-for='i in 5' :key='"energy" + i' class='col row'>
                        <div class='col-4 q-pt-xs text-center'>
                            <span>{{i}}</span>
                            <q-icon name='mdi-star' size='xs' class='q-pl-xs q-pb-md mt-6' color='yellow'></q-icon>
                        </div>
                        <div class='col-8 mt-6 text-left'>
                            <KeybindVue
                                class='energy-keybind text-center' 
                                v-model='$1t.settings.value.quickTag.energyKeys[i-1]'
                            ></KeybindVue>
                        </div>
                    </div>
                </div>
                
                <!-- Energy settings -->                
                <div class='q-mb-sm row justify-between text-grey-5 text-uppercase text-caption'>
                    <span>{{ t('settings.qt.tagFrame') }}</span>
                    <span class='text-grey-5 text-uppercase text-caption'>{{ t('settings.qt.saveTo') }}</span>
                </div>
                <q-select
                    v-model='$1t.settings.value.quickTag.energyTag.type'
                    dense
                    filled
                    :label='t("settings.qt.tagType")'
                    :options='["rating", "symbol"]'                    
                    style='margin-bottom: 40px;'     
                    popup-content-class='no-shadow'               
                ></q-select>
                
                <div v-if='$1t.settings.value.quickTag.energyTag.type != "rating"' class='row'>
                    <div class='col-2 q-pr-md'>
                        <q-input v-model='$1t.settings.value.quickTag.energyTag.symbol' filled dense :label='t("settings.qt.symbol")'></q-input>
                    </div>
                    <div class='col-10 q-mb-xs' :style='"margin-bottom: -4px"'>
                        <TagFields dense v-model='$1t.settings.value.quickTag.energyTag.tag'></TagFields>
                    </div>
                </div>
                
                <!-- Mood tag -->
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 24px; margin-bottom: 35px"' inset color="darker"/>
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg text-center' style='margin-top: 31px;'>{{ t('settings.qt.mood') }}</div>
                <div class='text-grey-5 text-uppercase text-caption q-mt-md q-mb-sm row justify-between'>
                    <span>{{ t('settings.qt.tagFrame') }}</span>
                    <span class='text-grey-5 text-uppercase text-caption'>{{ t('settings.qt.saveTo') }}</span>
                </div>
                <TagFields class='q-mb-sm' v-model='$1t.settings.value.quickTag.moodTag'></TagFields>

                <!-- Moods -->
                <div class='q-mb-sm q-mt-md text-grey-5 text-uppercase text-caption row justify-between'>
                    <span>{{ t('settings.qt.values') }}</span>
                    <span class='text-grey-5 text-uppercase text-caption'>{{ t('settings.qt.keybinds') }}</span>
                </div>
                <div class='q-mb-md'>
                    <draggable v-model='$1t.settings.value.quickTag.moods' :item-key='(e: any) => `mood`'>
                        <template #item='{ element: mood, index: i }'>
                            <div class='row justify-around'>
                                <q-input 
                                    clearable 
                                    @clear='$1t.settings.value.quickTag.moods.splice(i, 1)' 
                                    v-model='$1t.settings.value.quickTag.moods[i].mood' 
                                    filled 
                                    dense 
                                    class='col-5 q-pr-md q-mb-sm'
                                ></q-input>
                                <q-select 
                                    v-model='$1t.settings.value.quickTag.moods[i].color' 
                                    dense 
                                    filled 
                                    :label='t("settings.qt.color")'                                    
                                    :options='colors' 
                                    :label-color='$1t.settings.value.quickTag.moods[i].color'
                                    :color='$1t.settings.value.quickTag.moods[i].color'
                                    class='col-5 q-pr-md'
                                    popup-content-class='no-shadow'
                                ></q-select>
                                <KeybindVue
                                    class='col-2 text-center' 
                                    v-model='$1t.settings.value.quickTag.moods[i].keybind'
                                ></KeybindVue>
                            </div>
                        </template>
                    </draggable>

                    <!-- Add new mood -->
                    <div class='q-mt-sm q-mb-sm text-uppercase text-primary text-subtitle2'>{{ t('settings.qt.addMood') }}</div>
                    <div class='row'>
                        <q-input v-model='newMood.mood' filled dense class='col-5 q-pr-md q-mb-lg'></q-input>
                        <q-select v-model='newMood.color' :options='colors' filled dense class='col-5 q-pr-md' popup-content-class='no-shadow'></q-select>
                        <div class='col-1'>
                        <q-btn flat round icon='mdi-plus' @click='addMood' color='primary'></q-btn>  
                        </div>                      
                    </div>

                    <!-- Sort moods -->
                    <div class='q-mt-sm q-mb-sm text-uppercase text-primary text-subtitle2'>{{ t('settings.qt.sortMoods') }}</div>
                    <div class='row'>
                        <q-btn class='q-mr-sm' flat round color='white' size='sm' icon='mdi-sort-alphabetical-ascending' @click='sortMoods(1)'></q-btn>
                        <q-btn class='q-mr-sm' flat round color='white' size='sm' icon='mdi-sort-alphabetical-descending' @click='sortMoods(-1)'></q-btn>
                    </div>
                </div>
                
                <!-- Genres -->
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 16px; margin-bottom: 35px"' inset color="darker"/>
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg text-center' style='margin-top: 31px;'>{{ t('settings.qt.genre') }}</div>
                <div class='text-grey-5 text-uppercase text-caption q-mt-md q-mb-sm row justify-between'>
                    <span>{{ t('settings.qt.values') }}</span>
                    <span class='text-grey-5 text-uppercase text-caption'>{{ t('settings.qt.keybinds') }}</span>
                </div>
                <div>
                    <draggable v-model='$1t.settings.value.quickTag.genres' :item-key='(e: any) => `genre`'>
                        <template #item='{ element, index: i }'>
                            <div>
                                <div class='row q-my-sm'>
                                    <q-input 
                                        clearable
                                        filled 
                                        dense 
                                        class='col-10' 
                                        v-model="$1t.settings.value.quickTag.genres[i].genre"
                                        @clear='$1t.settings.value.quickTag.genres.splice(i, 1)'
                                    ></q-input>
                                    <KeybindVue
                                        class='col-2 text-center'
                                        v-model='$1t.settings.value.quickTag.genres[i].keybind'
                                    ></KeybindVue>
                                </div>
                                <div class='row'>
                                    <div class='col-2 text-body q-mt-sm text-primary'>{{ t('settings.qt.subgenres') }} </div>
                                    <q-input
                                        clearable
                                        filled
                                        dense
                                        class='col-10'
                                        :placeholder='t("settings.qt.subgenrePlaceholder")'
                                        @update:model-value='(e) => onSubgenreInput(e as string, i)'
                                        :model-value='($1t.settings.value.quickTag.genres[i].subgenres||[]).join(",")'
                                    ></q-input>
                                </div>
                                <div class='q-mt-xl'></div>
                            </div>
                        </template>
                    </draggable>

                    <!-- Add new genre -->
                    <div class='q-mb-sm text-uppercase text-primary text-subtitle2'>{{ t('settings.qt.addGenre') }}</div>
                    <div class='row'>
                        <q-input filled dense class='col-10 q-pr-md' v-model='newGenre'></q-input>
                        <div class='col-1'>
                            <q-btn flat round icon='mdi-plus' @click='addGenre' color='primary'></q-btn>
                        </div>
                    </div>
                    
                    <!-- Subgenre tag -->
                    <div class='q-mt-md q-mb-sm'>
                        <q-checkbox 
                            :label='t("settings.qt.customSubgenreTag")' 
                            :model-value="!!$1t.settings.value.quickTag.subgenreTag"
                            @update:model-value="(v) => enableCustomSubgenreTag(v)"
                        ></q-checkbox>
                        <TagFields v-if='$1t.settings.value.quickTag.subgenreTag' class='col-10 q-mt-sm q-mb-md' style='margin-bottom: 20px;' dense v-model='$1t.settings.value.quickTag.subgenreTag'></TagFields>
                    </div>

                    <!-- Sort genres -->
                    <div class='q-mt-sm q-mb-sm text-uppercase text-primary text-subtitle2'>{{ t('settings.qt.sortGenres') }}</div>
                    <div class='row'>
                        <q-btn class='q-mr-sm' flat round color='white' size='sm' icon='mdi-sort-alphabetical-ascending' @click='sortGenres(1)'></q-btn>
                        <q-btn class='q-mr-sm' flat round color='white' size='sm' icon='mdi-sort-alphabetical-descending' @click='sortGenres(-1)'></q-btn>
                    </div>

                </div>
                </div>

            <!-- Quicktag custom -->
            <div v-if='qtSubTab == "custom"'>

                <!-- Separators -->
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-sm q-mb-sm text-center'>{{ t('at.adv.separators') }}</div>
                <div class='text-center' style='margin-bottom: 40px;'>
                    <Separators v-model='$1t.settings.value.quickTag.separators'></Separators>
                </div>                

            <!-- Advanced -->
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-sm text-center'>{{ t('at.adv.tagOptions') }}</div>
                <div class='text-center' style='margin-bottom: 20px;'>
                    <q-input 
                        v-model='$1t.settings.value.quickTag.id3CommLang' 
                        filled dense
                        :label='t("at.adv.id3CommLang")'
                        class='input'
                        :rules="[val => !val || val.length == 3]"
                    ></q-input>
                </div>
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 20px; margin-bottom: 35px"' inset color="darker"/>

                <!-- Note tag -->
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-sm text-center' style='margin-top: 35px;'>{{ t('qt.note.title') }}</div>
                    <div class='text-grey-5 text-uppercase text-caption q-mt-md q-mb-sm row justify-between'>
                    <span>{{ t('settings.qt.tagFrame') }}</span>
                    <span class='text-grey-5 text-uppercase text-caption'>{{ t('settings.qt.keybind') }}</span>
                </div>
                <div class='row'>
                    <TagFields class='col-10 q-mb-md' style='margin-bottom: 20px;' dense v-model='$1t.settings.value.quickTag.noteTag.tag'></TagFields>
                    <KeybindVue
                        class='col-2 text-center' 
                        v-model='$1t.settings.value.quickTag.noteTag.keybind'
                    ></KeybindVue>
                </div>

                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 0px; margin-bottom: 35px"' inset color="darker"/>
                <div class='q-mb-lg' style='margin-bottom: 29px;'></div>                
                <div v-for='(tag, i) in $1t.settings.value.quickTag.custom' :key='"tag"+i'>
                    <div class='row'>
                        <div class='text-subtitle1 text-bold q-mb-sm' style='margin-top: var(--space-2);' v-if='!customQTEdit[i]'>{{tag.name}}</div>
                        <q-input dense filled v-if='customQTEdit[i]' v-model='$1t.settings.value.quickTag.custom[i].name'></q-input>
                        <div class='q-mx-md mt-2'>
                            <q-btn
                                size='sm' 
                                flat 
                                round 
                                :icon='customQTEdit[i] ? "mdi-check" : "mdi-pencil"' 
                                class='q-mr-sm'                                 
                                color='primary' 
                                @click='editCustomQT(i)'
                            ></q-btn>
                            
                            <!-- Reordering -->
                            <q-btn size='sm' class='q-mr-sm' flat round icon='mdi-chevron-up' color='primary' @click='reorderCustomQT(i, -1)' v-if='i > 0'></q-btn>
                            <q-btn size='sm' class='q-mr-sm' flat round icon='mdi-chevron-down' color='primary' @click='reorderCustomQT(i, 1)' v-if='i != $1t.settings.value.quickTag.custom.length - 1'></q-btn>
                            <q-btn size='sm' class='q-mr-sm' flat round icon='mdi-sort-alphabetical-ascending' color='primary' @click='sortCustomQT(i, 1)'></q-btn>
                            <q-btn size='sm' class='q-mr-sm' flat round icon='mdi-sort-alphabetical-descending' color='primary' @click='sortCustomQT(i, -1)'></q-btn>
                            <!-- Delete -->
                            <q-btn size='sm' flat round icon='mdi-delete' color='red' @click='deleteCustomQT(i)'></q-btn>

                        </div>
                    </div>
                    
                    <TagFields class='q-pt-sm' v-model='$1t.settings.value.quickTag.custom[i].tag'></TagFields>

                    <!-- Values -->
                    <draggable v-model='tag.values' :item-key='(e: any) => `qtc-${i}`'>
                        <template #item='{ element, index: j }'>
                            <div class='row'>
                                <q-btn class='col-1 q-mt-sm' round flat icon='mdi-close' @click='$1t.settings.value.quickTag.custom[i].values.splice(j, 1)'></q-btn>
                                <q-input 
                                    class='col-9 q-px-sm q-pt-sm' 
                                    dense 
                                    filled 
                                    v-model='$1t.settings.value.quickTag.custom[i].values[j].val'
                                ></q-input>
                                <KeybindVue
                                    class='col-2 text-center q-pt-sm'
                                    v-model='$1t.settings.value.quickTag.custom[i].values[j].keybind'
                                ></KeybindVue>
                            </div>
                        </template>
                    </draggable>

                    <!-- Add new value -->
                    <q-btn 
                        flat 
                        color='primary' 
                        class='q-mt-sm q-mb-sm' 
                        style='margin-bottom: 22px;'
                        icon='mdi-plus'
                        @click='addNewQTValue(i)'
                    >{{ t('settings.qt.addValue') }}</q-btn>
                </div>

                <!-- Add new tag -->                
                <div class='q-mb-lg'></div>
                <div class='row q-mt-md'>
                    <div class='q-mb-sm text-uppercase text-primary text-subtitle2 q-my-lg col-4'>{{ t('settings.qt.addSection') }}</div>
                    <q-input v-model='newCustomQT' filled :label='t("settings.qt.name")' class='q-mt-sm col-7 q-pr-md'></q-input>
                    <div class='q-mt-md col-1'>
                        <q-btn round flat icon='mdi-plus' color='primary' @click='addCustomQT'></q-btn>
                    </div>
                </div>
            </div>

            </div>

            <!-- Edit settings -->
            <div v-if='tab == "edit"'>
                <div class='text-uppercase text-primary text-subtitle1 text-bold q-mb-md text-center'>{{ t('settings.tab.edit') }}</div>
                <div class='row items-center justify-between q-mt-sm q-mb-xs'>
                    <div class='text-uppercase text-primary text-subtitle2 text-bold'>{{ t('settings.editsFolder') }}</div>
                    <q-btn
                        v-if='defaultEditsDir && $1t.settings.value.editsExportDir !== defaultEditsDir'
                        flat dense no-caps size='xs' icon='mdi-restore' color='grey-4'
                        :label='t("settings.resetDefault")'
                        @click='$1t.settings.value.editsExportDir = defaultEditsDir; $1t.saveSettings(false)'
                    />
                </div>
                <div class='text-caption text-grey-5 q-mb-sm'>{{ t('settings.editsFolderHint') }}</div>
                <ToolInputExplorer
                    v-model='$1t.settings.value.editsExportDir'
                    :folders-only='true'
                    :label='t("settings.editsFolder")'
                    @update:model-value='$1t.saveSettings(false)'
                />
            </div>

            <!-- Advanced -->
            <SettingsGeneral v-show='tab == "advanced"' />

            <!-- Explorer transfer settings -->
            <SettingsTransfers v-if='tab == "explorer"' />

            <!-- Stream settings -->
            <SettingsDownloads v-if='tab == "stream"' />

        </q-card-section>
    </q-card>

</q-dialog>
</template>

<script lang='ts' setup>
import { colors } from './settings/colors';
import SettingsGeneral from './settings/SettingsGeneral.vue';
import SettingsTransfers from './settings/SettingsTransfers.vue';
import SettingsDownloads from './settings/SettingsDownloads.vue';
import draggable from 'vuedraggable';
import { computed, Ref, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { FrameName, Keybind } from '../scripts/utils';
import KeybindVue from './Keybind.vue';
import ToolInputExplorer from './ToolInputExplorer.vue';
import Separators from './Separators.vue';
import TagFields from './TagFields.vue';

const props = defineProps({
    modelValue: { type: Boolean, required: true }
});
const $1t = get1t();
const { t } = useI18n();





const open = ref(props.modelValue);
const tab = ref('quicktag');
const qtSubTab = ref('default');
const newMood: Ref<{ mood?: string, color: string, keybind?: Keybind }> = ref({ mood: undefined, color: 'red', keybind: undefined });
const newGenre = ref<string | undefined>();
const newCustomQT = ref('');
const customQTEdit = ref<boolean[]>([]);
const emit = defineEmits(['close']);











// Adds new quicktag mood
function addMood() {
    if (newMood.value.mood) {
        // Exists
        if ($1t.settings.value.quickTag.moods.find(m => newMood.value.mood!.toLowerCase() == m.mood.toLowerCase())) return;
        $1t.settings.value.quickTag.moods.push(JSON.parse(JSON.stringify(newMood.value)));
        newMood.value.mood = undefined;
    }
}

/// Sort moods
function sortMoods(dir: 1 | -1 = 1) {
    $1t.settings.value.quickTag.moods.sort((a, b) => {
        if (a.mood.toLowerCase() > b.mood.toLowerCase()) {
            return 1 * dir;
        }
        if (a.mood.toLowerCase() < b.mood.toLowerCase()) {
            return -1 * dir;
        }
        return 0;
    });
}

// Add new genre
function addGenre() {
    if (!newGenre.value || newGenre.value.trim() == "") return;
    if ($1t.settings.value.quickTag.genres.find((g) => g.genre.toLowerCase() == newGenre.value!.toLowerCase())) return;
    $1t.settings.value.quickTag.genres.push({genre: newGenre.value, keybind: undefined, subgenres: []});
    newGenre.value = undefined;
}

/// Sort genres
function sortGenres(dir: 1 | -1 = 1) {
    $1t.settings.value.quickTag.genres.sort((a, b) => {
        if (a.genre.toLowerCase() > b.genre.toLowerCase()) {
            return 1 * dir;
        }
        if (a.genre.toLowerCase() < b.genre.toLowerCase()) {
            return -1 * dir;
        }
        return 0;
    });
}

// On subgenres changed
function onSubgenreInput(e: string | null, i: number) {
    if (!e) {
        $1t.settings.value.quickTag.genres[i].subgenres = [];
        return;
    }
    $1t.settings.value.quickTag.genres[i].subgenres = e.split(",");
}

/// Enable custom subgenre tag
function enableCustomSubgenreTag(enable: boolean) {
    if (enable) {
        $1t.settings.value.quickTag.subgenreTag = new FrameName('TCON', 'GENRE', '©gen');
    } else {
        $1t.settings.value.quickTag.subgenreTag = undefined;
    }
}






const defaultStreamDir = computed(() => $1t.info.value.systemDirs?.defaultStreamDir || '');
const defaultEditsDir = computed(() => $1t.info.value.systemDirs?.defaultEditsDir || '');

watch(open, (isOpen) => {
    if (!isOpen) return;
    if (!$1t.settings.value.streamDownloadDir?.trim() && defaultStreamDir.value) {
        $1t.settings.value.streamDownloadDir = defaultStreamDir.value;
    }
    if (!$1t.settings.value.editsExportDir?.trim() && defaultEditsDir.value) {
        $1t.settings.value.editsExportDir = defaultEditsDir.value;
    }
}, { immediate: true });



// Add new custom quicktag
function addCustomQT() {
    $1t.settings.value.quickTag.custom.push({
        name: newCustomQT.value,
        tag: FrameName.same('CUSTOM'),
        values: []
    });
    newCustomQT.value = '';
}

// Delete and edit custom qt tag
function deleteCustomQT(i: number) {
    $1t.settings.value.quickTag.custom.splice(i, 1);
}

function editCustomQT(i: number) {
    customQTEdit.value[i] = !customQTEdit.value[i];
}

/// Sort custom QT alphabetically
function sortCustomQT(i: number, dir: 1 | -1 = 1) {
    $1t.settings.value.quickTag.custom[i].values.sort((a, b) => {
        if (a.val.toLowerCase() > b.val.toLowerCase()) {
            return 1 * dir;
        }
        if (a.val.toLowerCase() < b.val.toLowerCase()) {
            return -1 * dir;
        }
        return 0;
    });
}

function addNewQTValue(i: number) {
    $1t.settings.value.quickTag.custom[i].values.push({val: "New", keybind: undefined});
    //TODO: Focus on new value
}

// Move QT tag
function reorderCustomQT(now: number, offset: number) {
    let item = $1t.settings.value.quickTag.custom[now + offset];
    $1t.settings.value.quickTag.custom[now + offset] = $1t.settings.value.quickTag.custom[now];
    $1t.settings.value.quickTag.custom[now] = item;
    // let item = $1t.settings.value.quickTag.custom.splice(now, 1);
    // $1t.settings.value.quickTag.custom.splice(now + offset, 0, item[0]);
    
}

// Save on close
function close() {
    $1t.saveSettings();
    emit("close");
}

// Watch if opened or no
watch(props, () => {
    open.value = props.modelValue;
});


</script>

<style src='./Settings.css'></style>
