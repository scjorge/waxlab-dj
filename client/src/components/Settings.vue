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
            <div v-if='tab == "advanced"'>
                
                <!-- Open settings folder -->
                <div class='text-center q-mb-xl'>
                <q-btn dense unelevated
                    color='primary'
                    class='rounded-borders q-px-md q-mt-xs text-weight-medium text-black'
                    @click='$1t.send("openSettingsFolder")'
                >{{ t('settings.gen.openDataFolder') }}</q-btn>
                </div>
                
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: -8px; margin-bottom: 35px"' inset color="darker"/>
                
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-xs text-left'>{{ t('settings.gen.display') }}</div>
                <q-checkbox
                    v-model='$1t.settings.value.helpButton'
                    :label='t("settings.gen.showHelp")'
                    class='checkbox'
                ></q-checkbox>     

                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-xs text-left'>{{ t('common.player') }}</div>
                <q-checkbox
                    v-model='$1t.settings.value.continuePlayback'
                    :label='t("settings.gen.continuePlayback")'
                    class='checkbox'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-checkbox><br>
                <q-checkbox
                    v-model='$1t.settings.value.playOnSeek'
                    :label='t("settings.gen.playOnSeek")'
                    class='checkbox'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-checkbox><br>
                <q-checkbox
                    v-model='$1t.settings.value.autoPlayNext'
                    :label='t("settings.gen.autoPlayNext")'
                    class='checkbox'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-checkbox><br>
                <q-checkbox
                    v-model='$1t.settings.value.alwaysStream'
                    :label='t("settings.gen.alwaysStream")'
                    class='checkbox'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-checkbox>
                <div class='text-caption text-grey-6 text-left q-ml-xl' style='max-width: 520px; margin-top: -4px;'>
                    {{ t('settings.gen.alwaysStreamHint') }}
                </div>
                        
                <!-- Color picker -->
                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-sm text-left'>{{ t('settings.language') }}</div>
                <q-select
                    v-model='$1t.settings.value.language'
                    filled
                    dense
                    emit-value
                    map-options
                    :options='LOCALE_OPTIONS'
                    style='max-width: 260px;'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-select>

                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-lg q-mb-md text-left'>{{ t('settings.primaryColor') }}</div>
                <q-color 
                    v-model='$1t.settings.value.primaryColor'
                    @change='colorChange'
                    flat
                ></q-color>
                <q-btn
                    @click='$1t.settings.value.primaryColor = "#00d2bf"; colorChange()'
                    color='primary'
                    flat
                    class='q-mt-sm'
                >
                    {{ t('settings.gen.resetColor') }}
                </q-btn>

                <!-- Library Roots & Smart Relocate (SQLite) -->
                <div class='q-mt-lg q-pt-md' style='border-top: 1px solid rgba(255,255,255,0.08);'>
                    <div class='row items-center justify-between q-mb-sm'>
                        <div class='text-subtitle1 text-primary text-bold'>{{ t('settings.roots.title') }}</div>
                        <q-btn flat dense no-caps size='sm' icon='mdi-refresh' color='primary' :label='t("settings.roots.scan")' @click='loadLibraryRoots' />
                    </div>
                    <div class='text-caption text-grey-5 q-mb-sm'>{{ t('settings.roots.desc') }}</div>
                    <div v-if='explorerState.libraryRoots.length === 0' class='text-caption text-grey-6 q-mb-sm'>
                        {{ t('settings.roots.empty') }}
                    </div>
                    <div v-for='root in explorerState.libraryRoots' :key='root.rootId' class='q-pa-xs q-mb-xs rounded-borders row items-center justify-between no-wrap' style='background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.06);'>
                        <div class='col ellipsis q-pr-sm'>
                            <div class='row items-center no-wrap q-gutter-x-xs'>
                                <span class='text-caption text-weight-bold text-grey-2 ellipsis'>{{ root.label || root.rootId }}</span>
                                <q-badge dense :color='root.mounted ? "primary" : "amber-9"' :text-color='root.mounted ? "black" : "white"' style='font-size: var(--fs-2xs);'>
                                    {{ root.mounted ? 'ONLINE' : 'OFFLINE' }}
                                </q-badge>
                                <span class='text-caption text-grey-5 monospace'>{{ root.trackCount }} {{ t('exp.items') }}</span>
                                <span v-if='root.missingCount > 0' class='text-caption text-amber-4 monospace'>({{ root.missingCount }} missing)</span>
                            </div>
                            <div class='text-caption text-grey-6 ellipsis monospace' style='font-size: var(--fs-2xs);'>{{ root.lastMountPath || root.rootId }}</div>
                        </div>
                        <q-btn flat dense no-caps size='xs' color='primary' icon='mdi-link-variant' :label='t("settings.roots.relink")' @click='promptRelinkRoot(root.rootId, root.lastMountPath)' />
                    </div>

                    <div v-if='explorerState.missingSamples.length > 0' class='q-mt-sm'>
                        <div class='text-caption text-amber-4 text-weight-bold q-mb-xs'>{{ t('settings.roots.missingTitle') }}</div>
                        <div v-for='mp in explorerState.missingSamples.slice(0, 5)' :key='mp' class='row items-center justify-between no-wrap q-py-xs'>
                            <span class='col text-caption text-grey-5 ellipsis monospace' style='font-size: var(--fs-2xs);'>{{ mp }}</span>
                            <q-btn flat dense no-caps size='xs' color='primary' icon='mdi-folder-search-outline' :label='t("settings.roots.locate")' @click='promptRelocateMissing(mp)' />
                        </div>
                    </div>
                </div>

                <!-- Updates section -->
                <div class='q-mt-lg q-pt-md' style='border-top: 1px solid rgba(255,255,255,0.08);'>
                    <div class='text-subtitle1 text-primary text-bold q-mb-sm'>{{ t('settings.gen.updates') }}</div>

                    <!-- WaxLab DJ -->
                    <div class='row items-center justify-between q-py-xs'>
                        <div class='column'>
                            <div class='text-body2 text-white text-weight-medium'>
                                WaxLab DJ
                                <span class='monospace text-caption text-grey-4 q-ml-xs'>v{{ $1t.info.value.version || '—' }}</span>
                            </div>
                            <div v-if='appUpdateStatus' class='text-caption' :class='appUpdateInfo ? "text-primary" : "text-grey-5"'>
                                {{ appUpdateStatus }}
                            </div>
                        </div>
                        <div class='row items-center q-gutter-xs'>
                            <q-btn
                                dense
                                flat
                                no-caps
                                size='sm'
                                color='grey-3'
                                icon='mdi-refresh'
                                :label='t("settings.gen.checkUpdate")'
                                :loading='checkingAppUpdate'
                                :disable='updatingApp'
                                @click='checkAppUpdateNow'
                            />
                            <q-btn
                                v-if='appUpdateInfo'
                                dense
                                unelevated
                                no-caps
                                size='sm'
                                color='primary'
                                text-color='black'
                                icon='mdi-download'
                                :label='t("settings.gen.installUpdate")'
                                :loading='updatingApp'
                                @click='applyAppUpdateNow'
                            />
                        </div>
                    </div>

                    <!-- yt-dlp -->
                    <div class='row items-center justify-between q-py-xs q-mt-xs'>
                        <div class='column'>
                            <div class='text-body2 text-white text-weight-medium'>
                                yt-dlp
                                <span class='monospace text-caption text-grey-4 q-ml-xs'>{{ ytdlpVersion || t('settings.gen.notInstalled') }}</span>
                            </div>
                            <div v-if='ytdlpStatus' class='text-caption' :class='ytdlpUpdateAvailable ? "text-primary" : "text-grey-5"'>
                                {{ ytdlpStatus }}
                            </div>
                        </div>
                        <div class='row items-center q-gutter-xs'>
                            <q-btn
                                dense
                                flat
                                no-caps
                                size='sm'
                                color='grey-3'
                                icon='mdi-refresh'
                                :label='t("settings.gen.checkUpdate")'
                                :loading='checkingYtdlp'
                                :disable='updatingYtdlp'
                                @click='checkYtdlpNow'
                            />
                            <q-btn
                                v-if='ytdlpUpdateAvailable || !ytdlpVersion'
                                dense
                                unelevated
                                no-caps
                                size='sm'
                                color='primary'
                                text-color='black'
                                icon='mdi-download'
                                :label='t("settings.gen.installUpdate")'
                                :loading='updatingYtdlp'
                                @click='applyYtdlpUpdateNow'
                            />
                        </div>
                    </div>
                </div>
            </div>

            <!-- Explorer transfer settings -->
            <div v-if='tab == "explorer"'>
                <div class='text-uppercase text-primary text-subtitle1 text-bold q-mb-xs text-center'>{{ t('transfer.settings') }}</div>
                <div class='text-caption text-grey-5 text-center q-mb-md'>{{ t('transfer.backgroundNote') }}</div>

                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mt-sm q-mb-xs'>{{ t('transfer.conflictPolicy') }}</div>
                <q-option-group
                    v-model='transferState.preferences.conflictPolicy'
                    :options='conflictOptions'
                    color='primary'
                    dense
                    class='q-mb-md text-body2'
                    @update:model-value='persistTransferPrefs'
                />

                <q-separator class='q-my-md' color='darker' />

                <div class='q-mb-md'>
                    <q-toggle
                        v-model='transferState.preferences.verifyChecksum'
                        :label='t("transfer.verifyChecksum")'
                        color='primary'
                        @update:model-value='persistTransferPrefs'
                    />
                    <div class='text-caption text-grey-5 q-ml-xl'>
                        {{ t('transfer.verifyChecksumTip') }}
                    </div>
                </div>

                <div>
                    <q-toggle
                        v-model='transferState.preferences.sanitizeFatNames'
                        :label='t("transfer.sanitizeFat")'
                        color='primary'
                        @update:model-value='persistTransferPrefs'
                    />
                    <div class='text-caption text-grey-5 q-ml-xl'>
                        {{ t('transfer.sanitizeFatTip') }}
                    </div>
                </div>
            </div>

            <!-- Stream settings -->
            <div v-if='tab == "stream"'>
                <div class='text-uppercase text-primary text-subtitle1 text-bold q-mb-md text-center'>{{ t('settings.tab.downloads') }}</div>
                <div class='row items-center justify-between q-mt-sm q-mb-xs'>
                    <div class='text-uppercase text-primary text-subtitle2 text-bold'>{{ t('settings.downloadsFolder') }}</div>
                    <q-btn
                        v-if='defaultStreamDir && $1t.settings.value.streamDownloadDir !== defaultStreamDir'
                        flat dense no-caps size='xs' icon='mdi-restore' color='grey-4'
                        :label='t("settings.resetDefault")'
                        @click='$1t.settings.value.streamDownloadDir = defaultStreamDir; $1t.saveSettings(false)'
                    />
                </div>
                <ToolInputExplorer
                    v-model='$1t.settings.value.streamDownloadDir'
                    :folders-only='true'
                    :label='t("settings.downloadsFolder")'
                    @update:model-value='$1t.saveSettings(false)'
                />

                <q-separator class='q-my-lg' color='darker' />

                <div class='text-uppercase text-primary text-subtitle2 text-bold q-mb-xs'>{{ t('settings.downloadsTemplate') }}</div>
                <q-input
                    filled
                    dense
                    class='monospace'
                    v-model='$1t.settings.value.streamDownloadTemplate'
                    :label='t("settings.downloadsTemplate")'
                    placeholder='${artists} - ${title}'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-input>

                <div class='row items-center q-gutter-xs q-mt-sm'>
                    <q-chip
                        v-for='tok in DOWNLOAD_TOKENS'
                        :key='tok.token'
                        dense
                        clickable
                        outline
                        color='primary'
                        class='monospace'
                        @click='insertDownloadToken(tok.token)'
                    >
                        {{tok.token}}
                        <q-tooltip>{{tok.desc}}</q-tooltip>
                    </q-chip>
                </div>

                <div class='row items-center q-gutter-xs q-mt-xs'>
                    <q-btn flat dense no-caps size='sm' color='grey-4' label='${artists} - ${title}' @click='setDownloadTemplate("${artists} - ${title}")'></q-btn>
                    <q-btn flat dense no-caps size='sm' color='grey-4' label='${title} - ${album}' @click='setDownloadTemplate("${title} - ${album}")'></q-btn>
                    <q-btn flat dense no-caps size='sm' color='grey-4' label='${artist} - ${title} [${platform}]' @click='setDownloadTemplate("${artist} - ${title} [${platform}]")'></q-btn>
                </div>

                <div class='q-mt-md q-pa-sm bg-darker rounded-borders'>
                    <div class='text-body2 monospace text-primary q-mt-xs'>{{downloadPreview}}.{{downloadPreviewExt}}</div>
                </div>

                <q-separator class='q-my-lg' color='darker' />

                <q-checkbox
                    v-model='$1t.settings.value.streamConvertOnDownload'
                    :label='t("settings.downloadsConvert")'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-checkbox>
                <q-select
                    v-if='$1t.settings.value.streamConvertOnDownload'
                    filled
                    dense
                    class='q-mt-sm'
                    v-model='$1t.settings.value.streamConvertFormat'
                    :options='DOWNLOAD_CONVERT_FORMATS'
                    emit-value
                    map-options
                    :label='t("settings.downloadsConvertFormat")'
                    @update:model-value='$1t.saveSettings(false)'
                ></q-select>
            </div>

        </q-card-section>
    </q-card>

</q-dialog>
</template>

<script lang='ts' setup>
import draggable from 'vuedraggable';
import { computed, Ref, ref, watch } from 'vue';
import axios from 'axios';
import { compareVersions } from 'compare-versions';
import { get1t } from '../scripts/onetagger';
import { useServerEvent } from '../scripts/events';
import { LOCALE_OPTIONS, useI18n } from '../scripts/i18n';
import { FrameName, Keybind } from '../scripts/utils';
import KeybindVue from './Keybind.vue';
import ToolInputExplorer from './ToolInputExplorer.vue';
import Separators from './Separators.vue';
import TagFields from './TagFields.vue';
import { setCssVar, useQuasar } from 'quasar';
import { explorerState } from '../scripts/explorer';
import { saveTransferPreferences, transferState } from '../scripts/transfers';

const props = defineProps({
    modelValue: { type: Boolean, required: true }
});
const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();

const conflictOptions = computed(() => [
    { label: t('transfer.conflictRename'), value: 'rename' },
    { label: t('transfer.conflictSkipIdentical'), value: 'skipIdentical' },
    { label: t('transfer.conflictOverwrite'), value: 'overwrite' },
]);

function persistTransferPrefs() {
    saveTransferPreferences(transferState.value.preferences);
}

function loadLibraryRoots() {
    $1t.send('similarityRootsList', {
        streamDownloadDir: $1t.settings.value.streamDownloadDir || undefined,
    });
}

function promptRelinkRoot(rootId: string, currentPath: string) {
    $q.dialog({
        title: t('settings.roots.relink'),
        message: t('settings.roots.relinkPrompt'),
        prompt: { model: currentPath || '', type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
        ok: { color: 'primary', flat: true },
        cancel: { color: 'grey-5', flat: true },
    }).onOk((newPath: string) => {
        $1t.send('similarityRootRelink', { rootId, newPath: newPath.trim() });
    });
}

function promptRelocateMissing(oldPath: string) {
    $q.dialog({
        title: t('settings.roots.locate'),
        message: oldPath,
        prompt: { model: oldPath, type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
        ok: { color: 'primary', flat: true },
        cancel: { color: 'grey-5', flat: true },
    }).onOk((newPath: string) => {
        $1t.send('similarityRelocateMissing', { oldPath, newPath: newPath.trim() });
    });
}
const colors = [
    'amber',
    'blue', 'blue-4',
    'blue-grey', 'blue-grey-9',
    'brown',
    'cyan', 'cyan-10',
    'deep-orange', 'deep-orange-10',
    'deep-purple', 'deep-purple-4',
    'green', 'green-10',
    'grey', 'grey-8',
    'indigo', 'indigo-5',
    'light-blue', 'light-blue-10',
    'light-green', 
    'lime', 'lime-9',
    'orange',
    'pink', 'pink-4',
    'purple', 'purple-4',
    'red', 'red-10',
    'teal', 'teal-10',
    'yellow',
];
const open = ref(props.modelValue);
const tab = ref('quicktag');
const qtSubTab = ref('default');
const newMood: Ref<{ mood?: string, color: string, keybind?: Keybind }> = ref({ mood: undefined, color: 'red', keybind: undefined });
const newGenre = ref<string | undefined>();
const newCustomQT = ref('');
const customQTEdit = ref<boolean[]>([]);
const emit = defineEmits(['close']);

// Updates state (WaxLab DJ + yt-dlp)
const checkingAppUpdate = ref(false);
const updatingApp = ref(false);
const appUpdateStatus = ref('');
const appUpdateInfo = ref<{ version: string; url: string; assetUrl?: string } | null>(null);

const ytdlpVersion = ref<string | null>(null);
const checkingYtdlp = ref(false);
const updatingYtdlp = ref(false);
const ytdlpStatus = ref('');
const ytdlpUpdateAvailable = ref(false);

useServerEvent('ytdlpVersion', (json) => {
    ytdlpVersion.value = json.version || null;
});

useServerEvent('ytdlpUpdateResult', (json) => {
    updatingYtdlp.value = false;
    if (json.ok) {
        ytdlpVersion.value = json.version || ytdlpVersion.value;
        ytdlpUpdateAvailable.value = false;
        ytdlpStatus.value = `${t('settings.gen.upToDate')} (${ytdlpVersion.value || 'OK'})`;
    } else {
        ytdlpStatus.value = json.error || t('settings.gen.checkError');
    }
});

async function checkAppUpdateNow() {
    checkingAppUpdate.value = true;
    appUpdateStatus.value = t('settings.gen.checking');
    appUpdateInfo.value = null;
    try {
        const res = await axios.get('https://api.github.com/repos/scjorge/waxlab-dj/releases/latest', {
            headers: { Accept: 'application/vnd.github+json' },
        });
        const release = res.data;
        const latest = String(release?.tag_name || '').replace(/^v/i, '');
        const current = String($1t.info.value.version || '0.0.0').replace(/^v/i, '');
        if (latest && compareVersions(latest, current) === 1) {
            const os = $1t.info.value.os;
            const targetAssetName = os === 'macos'
                ? 'WaxLabDJ-mac.zip'
                : os === 'windows'
                    ? 'WaxLabDJ-windows.exe'
                    : 'WaxLabDJ-linux.tar.gz';
            const assets: any[] = Array.isArray(release.assets) ? release.assets : [];
            const matched = assets.find(a => a.name === targetAssetName);
            appUpdateInfo.value = {
                version: release.tag_name,
                url: release.html_url || 'https://github.com/scjorge/waxlab-dj/releases/latest',
                assetUrl: matched?.browser_download_url,
            };
            appUpdateStatus.value = `${t('settings.gen.updateAvailable')}: ${release.tag_name}`;
        } else {
            appUpdateStatus.value = `${t('settings.gen.upToDate')} (v${current})`;
        }
    } catch {
        appUpdateStatus.value = t('settings.gen.checkError');
    } finally {
        checkingAppUpdate.value = false;
    }
}

function applyAppUpdateNow() {
    if (!appUpdateInfo.value || updatingApp.value) return;
    if (!appUpdateInfo.value.assetUrl) {
        $1t.url(appUpdateInfo.value.url);
        return;
    }
    updatingApp.value = true;
    appUpdateStatus.value = t('settings.gen.updating');
    $1t.send('appSelfUpdate', { url: appUpdateInfo.value.assetUrl });
}

// Status of an update started here
useServerEvent('appUpdateStatus', (json) => {
    if (updatingApp.value && json.status === 'error') {
        updatingApp.value = false;
        appUpdateStatus.value = json.message || t('settings.gen.checkError');
    }
});

async function checkYtdlpNow() {
    checkingYtdlp.value = true;
    ytdlpStatus.value = t('settings.gen.checking');
    ytdlpUpdateAvailable.value = false;
    $1t.send('ytdlpVersion');
    try {
        const res = await axios.get('https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest', {
            headers: { Accept: 'application/vnd.github+json' },
        });
        const latest = String(res.data?.tag_name || '').trim();
        if (!ytdlpVersion.value) {
            ytdlpUpdateAvailable.value = true;
            ytdlpStatus.value = latest ? `${t('settings.gen.updateAvailable')}: ${latest}` : t('settings.gen.notInstalled');
        } else if (latest && latest !== ytdlpVersion.value) {
            ytdlpUpdateAvailable.value = true;
            ytdlpStatus.value = `${t('settings.gen.updateAvailable')}: ${latest}`;
        } else {
            ytdlpStatus.value = `${t('settings.gen.upToDate')} (${ytdlpVersion.value})`;
        }
    } catch {
        ytdlpStatus.value = t('settings.gen.checkError');
    } finally {
        checkingYtdlp.value = false;
    }
}

function applyYtdlpUpdateNow() {
    if (updatingYtdlp.value) return;
    updatingYtdlp.value = true;
    ytdlpStatus.value = t('settings.gen.updating');
    $1t.send('ytdlpUpdate');
}

// Primary color change
function colorChange() {
    setCssVar('primary', $1t.settings.value.primaryColor);
}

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


const DOWNLOAD_TOKENS = computed(() => [
    { token: '${title}', desc: t('settings.dlToken.title') },
    { token: '${artists}', desc: t('settings.dlToken.artists') },
    { token: '${artist}', desc: t('settings.dlToken.artist') },
    { token: '${album}', desc: t('settings.dlToken.album') },
    { token: '${isrc}', desc: t('settings.dlToken.isrc') },
    { token: '${platform}', desc: t('settings.dlToken.platform') },
    { token: '${id}', desc: t('settings.dlToken.id') },
]);

const DOWNLOAD_CONVERT_FORMATS = [
    { label: 'MP3 (320 kbps)', value: 'mp3_320', ext: 'mp3' },
    { label: 'MP3 (VBR V0)', value: 'mp3_v0', ext: 'mp3' },
    { label: 'FLAC (Lossless)', value: 'flac', ext: 'flac' },
    { label: 'WAV (16-bit PCM)', value: 'wav', ext: 'wav' },
    { label: 'AIFF (16-bit PCM)', value: 'aiff', ext: 'aiff' },
    { label: 'M4A / AAC (256 kbps)', value: 'm4a_256', ext: 'm4a' },
    { label: 'OGG Vorbis (q8)', value: 'ogg', ext: 'ogg' },
];

const downloadPreviewExt = computed(() => {
    if (!$1t.settings.value.streamConvertOnDownload) return 'flac';
    const found = DOWNLOAD_CONVERT_FORMATS.find(f => f.value === ($1t.settings.value.streamConvertFormat || 'mp3_320'));
    return found ? found.ext : 'mp3';
});

const downloadPreview = computed(() => {
    const raw = ($1t.settings.value.streamDownloadTemplate || '${artists} - ${title}').trim();
    return raw
        .replace(/\$\{artists\}/g, 'Daft Punk')
        .replace(/\$\{artist\}/g, 'Daft Punk')
        .replace(/\$\{title\}/g, 'One More Time')
        .replace(/\$\{album\}/g, 'Discovery')
        .replace(/\$\{isrc\}/g, 'GBDUW0000053')
        .replace(/\$\{platform\}/g, 'TIDAL')
        .replace(/\$\{id\}/g, '77646168')
        .replace(/[/\\:*?"<>|]/g, '_') || 'Daft Punk - One More Time';
});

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

function insertDownloadToken(token: string) {
    const cur = $1t.settings.value.streamDownloadTemplate || '';
    $1t.settings.value.streamDownloadTemplate = cur ? `${cur} ${token}` : token;
    $1t.saveSettings(false);
}

function setDownloadTemplate(tmpl: string) {
    $1t.settings.value.streamDownloadTemplate = tmpl;
    $1t.saveSettings(false);
}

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
    if (props.modelValue) {
        $1t.send('ytdlpVersion');
    }
});


</script>

<style>
.parent-card {
    max-height: 80vh;
    height: 78vh;
    width: 70vw;
    min-width: 600px;
}
.energy-keybind {
    margin-top: -2px;
}

.mt-2 {
    margin-top: 2px;
}

.mt-6 {
    margin-top: 6px;
}

.custom-sep {
    min-width: 601px;
    margin-inline-start: -10%;
}
</style>