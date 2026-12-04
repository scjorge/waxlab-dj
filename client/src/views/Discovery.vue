<template>
<div class="discovery-page row no-wrap full-width" :style="{ height: discRootHeight }">
    <!-- LEFT PANEL: Controls & Seeds -->
    <div class="discovery-sidebar column bg-darker relative-position" :style="{ width: sidebarWidth + 'px' }">
        <!-- Mode Switcher -->
        <div class="q-pa-sm sidebar-header">
            <q-btn-toggle
                v-model="state.mode"
                spread
                no-caps
                dense
                unelevated
                toggle-color="primary"
                toggle-text-color="black"
                color="dark"
                text-color="grey-4"
                class="disc-mode-toggle full-width"
                :options="[
                    { label: t('discovery.modeSeeds'), value: 'seeds' },
                    { label: t('discovery.modeJourney'), value: 'journey' },
                    { label: t('discovery.modeGalaxy'), value: 'galaxy' },
                    { label: t('discovery.modeClusters'), value: 'clusters' },
                ]"
                @update:model-value="onModeChange"
            />
        </div>

        <q-scroll-area class="col" style="width: 100%;" :content-style="{ width: '100%', maxWidth: '100%' }">
            <div class="disc-sidebar-inner">
            <!-- MODE 1: SEED & GROW -->
            <template v-if="state.mode === 'seeds'">
                <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.seedsTitle') }}</div>

                <!-- Seed from Playlist (Tree Picker) -->
                <div
                    class="row items-center no-wrap justify-between q-px-sm q-py-xs q-mb-sm rounded-borders cursor-pointer playlist-pick-box"
                    @click="playlistTreeDialog = true"
                >
                    <div class="row items-center no-wrap col" style="min-width: 0;">
                        <q-icon name="mdi-folder-music-outline" size="16px" color="primary" class="q-mr-xs" />
                        <div class="col ellipsis text-caption" :class="seedPlaylistLabel ? 'text-grey-2' : 'text-grey-5'">
                            {{ seedPlaylistLabel || t('discovery.fromPlaylist') }}
                        </div>
                    </div>
                    <q-btn
                        v-if="state.seedPlaylistId"
                        flat round dense size="xs" icon="mdi-close" color="grey-5"
                        @click.stop="state.seedPlaylistId = null"
                    />
                    <q-icon v-else name="mdi-chevron-down" size="16px" color="grey-5" />
                </div>

                <!-- Quick Track Picker & Use Playing Track -->
                <div class="row q-gutter-xs q-mb-xs">
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-music-box-multiple-outline"
                        :label="t('discovery.selectTracksBtn')"
                        class="col"
                        @click="openTrackPicker('seeds')"
                    />
                    <q-btn
                        v-if="$1t.player.value.path"
                        outline dense no-caps size="sm" color="teal-3" icon="mdi-play-box-outline"
                        :label="t('discovery.useCurrentPlayer')"
                        @click="useCurrentPlayerTrack('seeds')"
                    />
                </div>

                <!-- Search & add seed track -->
                <q-input
                    v-model="seedSearchQuery"
                    dense
                    outlined
                    dark
                    clearable
                    :placeholder="t('discovery.searchTrack')"
                    @update:model-value="onSearchInput"
                    @keydown.esc.stop.prevent="clearSearch('seeds')"
                    @blur="clearSuggestions('seeds')"
                >
                    <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
                </q-input>

                <div v-if="searchSuggestions.length > 0" class="seed-suggestions q-mt-xs q-mb-sm rounded-borders">
                    <div
                        v-for="tr in searchSuggestions"
                        :key="tr.trackId"
                        class="row items-center no-wrap justify-between q-px-xs q-py-xs suggestion-row cursor-pointer"
                        @mousedown.prevent="addSeed(tr, 'pos')"
                    >
                        <div class="col ellipsis text-caption text-grey-2" style="min-width: 0;">
                            {{ tr.artist ? `${tr.artist} - ` : '' }}{{ tr.title || tr.filename }}
                            <span v-if="tr.bpm" class="text-amber-4 q-ml-xs">{{ Math.round(tr.bpm) }}</span>
                            <span v-if="tr.key" class="text-primary q-ml-xs">{{ tr.key }}</span>
                        </div>
                        <div class="row no-wrap q-gutter-xs q-ml-xs">
                            <q-btn flat dense size="xs" color="positive" icon="mdi-plus-circle-outline" @mousedown.prevent.stop="addSeed(tr, 'pos')">
                                <q-tooltip>{{ t('discovery.addPos') }}</q-tooltip>
                            </q-btn>
                            <q-btn flat dense size="xs" color="negative" icon="mdi-minus-circle-outline" @mousedown.prevent.stop="addSeed(tr, 'neg')">
                                <q-tooltip>{{ t('discovery.addNeg') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </div>
                </div>

                <!-- Active Positive & Negative Seeds -->
                <div v-if="state.positiveSeeds.length > 0" class="q-mt-xs q-mb-xs">
                    <q-chip
                        v-for="s in state.positiveSeeds"
                        :key="'p-' + s.trackId"
                        dense
                        removable
                        color="teal-9"
                        text-color="white"
                        icon="mdi-plus"
                        class="q-ma-xs"
                        @remove="removeSeed(s.trackId, 'pos')"
                    >
                        <span class="ellipsis" style="max-width: 190px;">{{ s.artist ? `${s.artist} - ` : '' }}{{ s.title || s.filename }}</span>
                    </q-chip>
                </div>
                <div v-if="state.negativeSeeds.length > 0" class="q-mb-sm">
                    <q-chip
                        v-for="s in state.negativeSeeds"
                        :key="'n-' + s.trackId"
                        dense
                        removable
                        color="red-10"
                        text-color="white"
                        icon="mdi-minus"
                        class="q-ma-xs"
                        @remove="removeSeed(s.trackId, 'neg')"
                    >
                        <span class="ellipsis" style="max-width: 190px;">{{ s.artist ? `${s.artist} - ` : '' }}{{ s.title || s.filename }}</span>
                    </q-chip>
                </div>

                <q-separator dark class="q-my-sm" />

                <!-- Weights -->
                <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.weights') }}</div>
                <q-btn-toggle
                    v-model="state.matchPreset"
                    spread
                    no-caps
                    dense
                    unelevated
                    toggle-color="primary"
                    toggle-text-color="black"
                    color="dark"
                    text-color="grey-4"
                    class="q-mb-xs"
                    :options="[
                        { label: t('discovery.presetSonic'), value: 'sonic' },
                        { label: t('discovery.presetDj'), value: 'dj' },
                        { label: t('discovery.presetCustom'), value: 'custom' },
                    ]"
                    @update:model-value="applyPreset"
                />
                <div class="q-px-xs">
                    <div class="row justify-between text-caption text-grey-4 cursor-help">
                        <span>{{ t('discovery.wSonic') }}<q-tooltip>{{ t('disc.tip.wSonic') }}</q-tooltip></span>
                        <span class="monospace">{{ state.weights.sonic }}%</span>
                    </div>
                    <q-slider v-model="state.weights.sonic" :min="0" :max="100" dense color="primary" @update:model-value="state.matchPreset = 'custom'" />

                    <div class="row justify-between text-caption text-grey-4 cursor-help">
                        <span>{{ t('discovery.wBpm') }}<q-tooltip>{{ t('disc.tip.wBpm') }}</q-tooltip></span>
                        <span class="monospace">{{ state.weights.bpm }}%</span>
                    </div>
                    <q-slider v-model="state.weights.bpm" :min="0" :max="100" dense color="amber-5" @update:model-value="state.matchPreset = 'custom'" />

                    <div class="row justify-between text-caption text-grey-4 cursor-help">
                        <span>{{ t('discovery.wKey') }}<q-tooltip>{{ t('disc.tip.wKey') }}</q-tooltip></span>
                        <span class="monospace">{{ state.weights.key }}%</span>
                    </div>
                    <q-slider v-model="state.weights.key" :min="0" :max="100" dense color="pink-4" @update:model-value="state.matchPreset = 'custom'" />

                    <div class="row justify-between text-caption text-grey-4 cursor-help">
                        <span>{{ t('discovery.wEnergy') }}<q-tooltip>{{ t('disc.tip.wEnergy') }}</q-tooltip></span>
                        <span class="monospace">{{ state.weights.energy }}%</span>
                    </div>
                    <q-slider v-model="state.weights.energy" :min="0" :max="100" dense color="purple-4" @update:model-value="state.matchPreset = 'custom'" />
                </div>

                <q-separator dark class="q-my-sm" />

                <!-- Filters -->
                <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.filters') }}</div>
                <div class="q-px-xs q-mb-xs">
                    <div class="row justify-between text-caption text-grey-4 cursor-help">
                        <span>{{ t('discovery.minSimilarity') }}<q-tooltip>{{ t('disc.tip.minSim') }}</q-tooltip></span>
                        <span class="monospace">{{ state.minSimilarity }}%</span>
                    </div>
                    <q-slider v-model="state.minSimilarity" :min="0" :max="95" :step="5" dense color="teal-4" />
                </div>
                <div class="row q-gutter-xs q-mb-xs">
                    <q-input v-model.number="state.bpmMin" type="number" dense outlined dark clearable :label="t('discovery.bpmMin')" class="col" />
                    <q-input v-model.number="state.bpmMax" type="number" dense outlined dark clearable :label="t('discovery.bpmMax')" class="col" />
                </div>
                <q-toggle v-model="state.allowHalfDoubleBpm" dense color="primary" :label="t('discovery.halfDoubleBpm')" class="text-caption q-mb-xs" />

                <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-xs" />

                <q-select
                    v-model="state.sortBy"
                    :options="[
                        { label: t('discovery.sortScore'), value: 'score' },
                        { label: t('discovery.sortSonic'), value: 'sonic' },
                        { label: t('discovery.sortBpm'), value: 'bpm' },
                    ]"
                    emit-value
                    map-options
                    dense
                    outlined
                    dark
                    :label="t('discovery.sortBy')"
                    class="q-mb-xs"
                />

                <div class="q-px-xs q-mb-xs">
                    <div class="row justify-between text-caption text-grey-4 cursor-help">
                        <span>{{ t('discovery.resultsLimit') }}<q-tooltip>{{ t('disc.tip.limit') }}</q-tooltip></span>
                        <span class="monospace">{{ t('disc.top', { n: state.seedsLimit }) }}</span>
                    </div>
                    <q-slider v-model="state.seedsLimit" :min="5" :max="50" :step="5" dense color="primary" />
                </div>

                <div class="row items-center justify-between q-mt-xs">
                    <span class="text-caption text-grey-4">{{ t('discovery.camelotFilter') }}</span>
                    <q-btn v-if="state.allowedKeys.length > 0" flat dense size="xs" no-caps color="primary" :label="t('discovery.clearKeys')" @click="state.allowedKeys = []" />
                </div>
                <div class="camelot-grid q-mt-xs q-mb-sm">
                    <button
                        v-for="k in CAMELOT_KEYS"
                        :key="k"
                        type="button"
                        class="camelot-pill"
                        :class="{ 'camelot-pill-active': state.allowedKeys.includes(k) }"
                        @click="toggleCamelotKey(k)"
                    >
                        {{ k }}
                    </button>
                </div>

                <q-toggle v-model="state.excludeInAnyPlaylist" dense color="amber-5" :label="t('discovery.forgottenGems')" class="text-caption q-mb-md" />

                <q-btn
                    color="primary"
                    text-color="black"
                    icon="mdi-compass-outline"
                    :label="t('discovery.runDiscover')"
                    class="full-width text-weight-bold"
                    no-caps
                    :loading="state.loading"
                    @click="runDiscoverySeeds"
                />
            </template>

            <!-- MODE 2: SET JOURNEY -->
            <template v-else-if="state.mode === 'journey'">
                <div class="row q-gutter-xs q-mb-xs">
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-music-box-multiple-outline"
                        :label="t('discovery.selectTracksBtn')"
                        class="col"
                        @click="openTrackPicker('journey')"
                    />
                    <q-btn
                        v-if="$1t.player.value.path"
                        outline dense no-caps size="sm" color="teal-3" icon="mdi-play-box-outline"
                        :label="t('discovery.useCurrentPlayer')"
                        @click="useCurrentPlayerTrack('journey')"
                    />
                </div>
                <q-input
                    v-model="journeySearchQuery"
                    dense
                    outlined
                    dark
                    clearable
                    :placeholder="t('discovery.searchTrack')"
                    @update:model-value="onJourneySearchInput"
                    @keydown.esc.stop.prevent="clearSearch('journey')"
                    @blur="clearSuggestions('journey')"
                >
                    <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
                </q-input>

                <div v-if="journeySuggestions.length > 0" class="seed-suggestions q-mt-xs q-mb-sm rounded-borders">
                    <div
                        v-for="tr in journeySuggestions"
                        :key="'j-' + tr.trackId"
                        class="row items-center no-wrap justify-between q-px-xs q-py-xs suggestion-row cursor-pointer"
                        @mousedown.prevent="setJourneyEndpoint(tr, state.startTrack ? 'end' : 'start')"
                    >
                        <div class="col ellipsis text-caption text-grey-2" style="min-width: 0;">
                            {{ tr.artist ? `${tr.artist} - ` : '' }}{{ tr.title || tr.filename }}
                        </div>
                        <div class="row no-wrap q-gutter-sm q-ml-xs">
                            <q-btn flat dense size="xs" color="primary" label="A" class="q-px-xs" @mousedown.prevent.stop="setJourneyEndpoint(tr, 'start')" />
                            <q-btn flat dense size="xs" color="amber-5" label="B" class="q-px-xs" @mousedown.prevent.stop="setJourneyEndpoint(tr, 'end')" />
                        </div>
                    </div>
                </div>

                <div v-if="state.startTrack" class="q-pa-xs q-mt-xs rounded-borders bg-dark text-caption row items-center justify-between">
                    <span class="ellipsis text-primary">A: {{ state.startTrack.artist ? `${state.startTrack.artist} - ` : '' }}{{ state.startTrack.title || state.startTrack.filename }}</span>
                    <q-btn flat round dense size="xs" icon="mdi-close" @click="state.startTrack = null" />
                </div>
                <div v-if="state.endTrack" class="q-pa-xs q-mt-xs rounded-borders bg-dark text-caption row items-center justify-between">
                    <span class="ellipsis text-amber-5">B: {{ state.endTrack.artist ? `${state.endTrack.artist} - ` : '' }}{{ state.endTrack.title || state.endTrack.filename }}</span>
                    <q-btn flat round dense size="xs" icon="mdi-close" @click="state.endTrack = null" />
                </div>

                <q-separator dark class="q-my-sm" />

                <div class="row justify-between text-caption text-grey-4 cursor-help">
                    <span>{{ t('discovery.stepsCount') }}<q-tooltip>{{ t('disc.tip.steps') }}</q-tooltip></span>
                    <span class="monospace">{{ state.journeyStepsCount }}</span>
                </div>
                <q-slider v-model="state.journeyStepsCount" :min="4" :max="50" dense color="primary" class="q-mb-xs" />

                <div class="row justify-between text-caption text-grey-4 cursor-help">
                    <span>{{ t('discovery.maxBpmStep') }}<q-tooltip>{{ t('disc.tip.maxBpm') }}</q-tooltip></span>
                    <span class="monospace">±{{ state.maxBpmStep }} BPM</span>
                </div>
                <q-slider v-model="state.maxBpmStep" :min="2" :max="16" dense color="amber-5" class="q-mb-xs" />

                <q-select
                    v-model="state.energyArc"
                    :options="[
                        { label: t('discovery.arcBuild'), value: 'build' },
                        { label: t('discovery.arcSteady'), value: 'steady' },
                        { label: t('discovery.arcCooldown'), value: 'cooldown' },
                        { label: t('discovery.arcWave'), value: 'wave' },
                    ]"
                    emit-value
                    map-options
                    dense
                    outlined
                    dark
                    :label="t('discovery.energyArc')"
                    class="q-mb-sm"
                />

                <q-btn-toggle
                    v-model="state.journeyMatchMode"
                    spread
                    no-caps
                    dense
                    unelevated
                    toggle-color="primary"
                    toggle-text-color="black"
                    color="dark"
                    text-color="grey-4"
                    class="q-mb-xs"
                    :options="[
                        { label: t('discovery.presetSonic'), value: 'sonic' },
                        { label: t('discovery.presetDj'), value: 'balanced' },
                    ]"
                />

                <div class="row justify-between text-caption text-grey-4 q-mt-xs cursor-help">
                    <span>{{ t('discovery.minSimilarity') }}<q-tooltip>{{ t('disc.tip.minSimJourney') }}</q-tooltip></span>
                    <span class="monospace">{{ state.journeyMinSimilarity }}%</span>
                </div>
                <q-slider v-model="state.journeyMinSimilarity" :min="0" :max="95" :step="5" dense color="teal-4" class="q-mb-xs" />

                <q-toggle v-model="state.preferCompatibleKey" dense color="primary" :label="t('discovery.wKey')" class="text-caption q-mb-md" />

                <q-btn
                    color="primary"
                    text-color="black"
                    icon="mdi-map-marker-path"
                    :label="t('discovery.buildJourney')"
                    class="full-width text-weight-bold"
                    no-caps
                    :disable="!state.startTrack"
                    :loading="state.loading"
                    @click="runJourney"
                />
            </template>

            <!-- MODE 3: 2D GALAXY -->
            <template v-else-if="state.mode === 'galaxy'">
                <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.modeGalaxy') }}</div>
                <div class="text-caption text-grey-5 q-mb-sm">{{ t('discovery.lassoHint') }}</div>

                <q-select
                    v-model="state.mapColorBy"
                    :options="[
                        { label: t('discovery.colorGenre'), value: 'genre' },
                        { label: t('discovery.colorBpm'), value: 'bpm' },
                        { label: t('discovery.colorKey'), value: 'key' },
                        { label: t('discovery.presetSonic'), value: 'similarity' },
                    ]"
                    emit-value
                    map-options
                    dense
                    outlined
                    dark
                    :label="t('discovery.colorBy')"
                    class="q-mb-sm"
                    @update:model-value="onMapColorChange"
                />

                <div class="row q-gutter-xs q-mb-xs">
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-music-box-multiple-outline"
                        :label="t('discovery.selectTracksBtn')"
                        class="col"
                        @click="openTrackPicker('galaxy')"
                    />
                    <q-btn
                        v-if="$1t.player.value.path"
                        outline dense no-caps size="sm" color="teal-3" icon="mdi-play-box-outline"
                        :label="t('discovery.useCurrentPlayer')"
                        @click="useCurrentPlayerTrack('galaxy')"
                    />
                </div>
                <q-input
                    v-model="galaxySearchQuery"
                    dense
                    outlined
                    dark
                    clearable
                    :placeholder="t('discovery.mapRefPlaceholder')"
                    class="q-mb-xs"
                    @update:model-value="onGalaxySearchInput"
                    @keydown.esc.stop.prevent="clearSearch('galaxy')"
                    @blur="clearSuggestions('galaxy')"
                >
                    <template v-slot:prepend><q-icon name="mdi-magnify" size="xs" /></template>
                </q-input>
                <div v-if="galaxySuggestions.length > 0" class="seed-suggestions q-mb-xs rounded-borders">
                    <div
                        v-for="tr in galaxySuggestions"
                        :key="'g-' + tr.trackId"
                        class="row items-center no-wrap justify-between q-px-xs q-py-xs suggestion-row cursor-pointer"
                        @mousedown.prevent="setGalaxyRefTrack(tr)"
                    >
                        <div class="col ellipsis text-caption text-grey-2" style="min-width: 0;">
                            {{ tr.artist ? `${tr.artist} - ` : '' }}{{ tr.title || tr.filename }}
                        </div>
                    </div>
                </div>
                <div v-if="state.mapRefTrack" class="q-pa-xs q-mb-xs rounded-borders bg-dark text-caption row items-center justify-between">
                    <span class="ellipsis text-primary">{{ t('disc.ref', { name: (state.mapRefTrack.artist ? `${state.mapRefTrack.artist} - ` : '') + (state.mapRefTrack.title || state.mapRefTrack.filename) }) }}</span>
                    <q-btn flat round dense size="xs" icon="mdi-close" @click="clearGalaxyRefTrack" />
                </div>

                <div class="row justify-between text-caption text-grey-4 cursor-help">
                    <span>{{ t('discovery.minSimilarity') }}<q-tooltip>{{ t('disc.tip.minSimMap') }}</q-tooltip></span>
                    <span class="monospace">{{ state.mapMinSimilarity }}%</span>
                </div>
                <q-slider v-model="state.mapMinSimilarity" :min="0" :max="95" :step="5" dense color="teal-4" class="q-mb-xs" @change="loadGalaxyMap" />
                <div class="text-caption text-grey-5 q-mb-xs">{{ t('discovery.mapRightClickHint') }}</div>

                <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-sm" />

                <q-btn
                    color="primary"
                    text-color="black"
                    icon="mdi-creation"
                    :label="t('discovery.loadMap')"
                    class="full-width text-weight-bold q-mb-sm"
                    no-caps
                    :loading="state.mapLoading"
                    @click="loadGalaxyMap"
                />

                <template v-if="state.lassoPaths.length > 0">
                    <q-separator dark class="q-my-sm" />
                    <div class="text-caption text-primary text-weight-bold q-mb-xs">
                        {{ state.lassoPaths.length }} {{ t('discovery.lassoSelected') }}
                    </div>
                    <q-btn
                        outline
                        color="primary"
                        icon="mdi-playlist-plus"
                        :label="t('discovery.createFromLasso')"
                        class="full-width q-mb-xs"
                        no-caps
                        @click="savePathsAsPlaylist(state.lassoPaths)"
                    />
                    <q-btn
                        flat
                        color="grey-4"
                        :label="t('discovery.clearSel')"
                        class="full-width"
                        no-caps
                        @click="clearLasso"
                    />
                </template>
            </template>

            <!-- MODE 4: VIBE / AUTO-CLUSTERS -->
            <template v-else>
                <div class="text-caption text-weight-bold text-primary q-mb-xs">{{ t('discovery.clustersTitle') }}</div>
                <div class="text-caption text-grey-5 q-mb-sm">{{ t('discovery.clustersHint') }}</div>

                <div class="row justify-between text-caption text-grey-4 q-mb-xs">
                    <span>{{ t('discovery.clustersCount') }}</span>
                    <span class="monospace">{{ state.clustersNum === 0 ? 'Auto' : state.clustersNum }}</span>
                </div>
                <q-slider v-model="state.clustersNum" :min="0" :max="12" :step="1" dense color="primary" class="q-mb-sm" />

                <q-input v-model="state.genreFilter" dense outlined dark clearable :placeholder="t('discovery.genreFilter')" class="q-mb-sm" />

                <q-btn
                    color="primary"
                    text-color="black"
                    icon="mdi-shape-outline"
                    :label="t('discovery.runClusters')"
                    class="full-width text-weight-bold"
                    no-caps
                    :loading="state.clustersLoading"
                    @click="runClusters"
                />
            </template>
            </div>
        </q-scroll-area>
        <div class="disc-resizer" @mousedown.prevent="startSidebarResize"></div>
    </div>

    <!-- MAIN CONTENT -->
    <div class="col column discovery-main">
        <!-- Top Action Toolbar -->
        <div class="row items-center justify-between q-pa-sm discovery-toolbar">
            <div class="row items-center q-gutter-sm">
                <q-icon name="mdi-compass-outline" size="22px" color="primary" />
                <div>
                    <div class="text-subtitle1 text-weight-bold text-grey-1">{{ t('discovery.title') }}</div>
                    <div class="text-caption text-grey-5">
                        <span v-if="state.modelName" class="text-primary q-mr-sm">{{ state.modelName }}</span>
                        <span v-if="state.totalIndexed">{{ t('disc.indexed', { n: state.totalIndexed }) }}</span>
                        <span v-if="state.mode === 'seeds' && state.avgBpm" class="q-ml-sm text-amber-4">• ~{{ Math.round(state.avgBpm) }} BPM</span>
                        <span v-if="state.mode === 'seeds' && state.topKeys.length" class="q-ml-sm text-cyan-4">• {{ state.topKeys.join(', ') }}</span>
                    </div>
                </div>
            </div>

            <div class="row items-center q-gutter-xs">
                <template v-if="state.mode === 'seeds' && state.results.length > 0">
                    <q-btn flat dense no-caps size="sm" color="grey-4" :label="t('discovery.selectTop20')" @click="selectTop20" />
                    <q-btn v-if="selectedPaths.length > 0" flat dense no-caps size="sm" color="grey-4" :label="t('discovery.clearSel')" @click="selectedPaths = []" />
                    <q-btn
                        v-if="selectedPaths.length > 0"
                        outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                        :label="`${t('discovery.savePlaylist')} (${selectedPaths.length})`"
                        @click="savePathsAsPlaylist(selectedPaths)"
                    />
                    <q-btn v-if="selectedPaths.length > 0" flat dense no-caps size="sm" color="grey-3" icon="mdi-playlist-check" :label="t('discovery.addSelected')">
                        <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, selectedPaths)" />
                    </q-btn>
                </template>

                <template v-if="state.mode === 'journey' && state.journeySteps.length > 0">
                    <q-btn
                        outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                        :label="t('discovery.savePlaylist')"
                        @click="savePathsAsPlaylist(state.journeySteps.map(s => s.track.path))"
                    />
                </template>

            </div>
        </div>

        <!-- Error Banner -->
        <q-banner v-if="state.error" dense class="bg-red-10 text-white q-px-md q-py-xs">
            {{ state.error }}
        </q-banner>

        <!-- BODY: SEEDS RESULTS -->
        <q-scroll-area v-if="state.mode === 'seeds'" class="col">
            <div v-if="state.loading" class="row flex-center q-pa-xl">
                <q-circular-progress indeterminate color="primary" size="42px" />
            </div>
            <div v-else-if="state.results.length === 0" class="column flex-center text-grey-6 q-pa-xl">
                <q-icon name="mdi-compass-rose" size="56px" class="q-mb-sm text-grey-7" />
                <div class="text-body1 text-center" style="max-width: 440px;">{{ t('discovery.noResults') }}</div>
            </div>
            <div v-else class="disc-results-list q-gutter-y-xs">
                <div
                    v-for="(item, idx) in state.results"
                    :key="item.trackId"
                    :data-disc-idx="idx"
                    class="disc-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                    :class="{
                        'disc-row-playing': $1t.player.value.path === item.path,
                        'disc-row-focused': focusedIndex === idx,
                        'disc-row-missing': !item.available
                    }"
                    @click="focusedIndex = idx"
                >
                    <q-checkbox v-model="selectedPaths" :val="item.path" dense dark color="primary" class="q-mr-xs" />
                    <q-btn
                        flat round dense size="sm"
                        :icon="$1t.player.value.path === item.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                        :color="$1t.player.value.path === item.path ? 'primary' : 'grey-4'"
                        :disable="!item.available"
                        @click="togglePlay(item.path)"
                    />
                    <span class="text-caption text-grey-6 monospace q-mx-xs" style="width: 24px;">{{ idx + 1 }}</span>

                    <div class="col q-mr-sm" style="min-width: 0;">
                        <div class="row items-center no-wrap">
                            <span class="text-body2 text-grey-2 ellipsis">{{ item.title || item.filename }}</span>
                            <q-badge v-if="item.inPlaylistsCount === 0" color="teal-9" text-color="teal-2" class="q-ml-xs" :label="t('disc.new')">
                                <q-tooltip>{{ t('disc.tip.new') }}</q-tooltip>
                            </q-badge>
                        </div>
                        <div class="text-caption text-grey-5 ellipsis">
                            {{ item.artist || '—' }} <span v-if="item.genre">• {{ item.genre }}</span>
                            <span v-if="item.detectedStyles && item.detectedStyles.length" class="text-cyan-4 q-ml-xs">
                                • {{ item.detectedStyles.slice(0, 2).join(', ') }}
                                <q-tooltip>{{ t('disc.tip.styles') }}</q-tooltip>
                            </span>
                        </div>
                    </div>

                    <!-- BPM, Key & Energy -->
                    <div class="text-right q-mr-md monospace" style="width: 76px;">
                        <div class="text-caption text-amber-4">
                            {{ item.bpm ? Math.round(item.bpm) : '—' }} BPM
                            <q-tooltip>{{ t('disc.tip.bpm') }}</q-tooltip>
                        </div>
                        <div class="row items-center justify-end q-gutter-x-xs text-caption">
                            <span class="text-pink-4">
                                {{ item.key || '—' }}
                                <q-tooltip>{{ t('disc.tip.key') }}</q-tooltip>
                            </span>
                            <span v-if="item.energy != null" class="text-purple-4">
                                • E{{ Math.round(item.energy * 100) }}
                                <q-tooltip>{{ t('disc.tip.energyVal', { v: Math.round(item.energy * 100) }) }}</q-tooltip>
                            </span>
                        </div>
                    </div>

                    <!-- Match Breakdown -->
                    <div v-if="state.lastSeedCount > 0" class="breakdown-box q-mr-md">
                        <div class="row items-center justify-between text-caption">
                            <span class="text-grey-5">{{ t('disc.match') }}</span>
                            <span class="text-primary text-weight-bold monospace">{{ Math.round(item.score) }}%</span>
                            <q-tooltip>{{ t('disc.tip.score') }}</q-tooltip>
                        </div>
                        <div class="row q-gutter-x-xs q-mt-xs">
                            <div class="mini-bar-wrap">
                                <div class="mini-bar bg-primary" :style="{ width: item.sonicSimilarity + '%' }"></div>
                                <q-tooltip>{{ t('disc.tip.sonicVal', { v: Math.round(item.sonicSimilarity) }) }}</q-tooltip>
                            </div>
                            <div class="mini-bar-wrap">
                                <div class="mini-bar bg-amber-5" :style="{ width: item.bpmScore + '%' }"></div>
                                <q-tooltip>{{ t('disc.tip.bpmVal', { v: Math.round(item.bpmScore) }) }}</q-tooltip>
                            </div>
                            <div class="mini-bar-wrap">
                                <div class="mini-bar bg-pink-4" :style="{ width: item.keyScore + '%' }"></div>
                                <q-tooltip>{{ t('disc.tip.keyVal', { v: Math.round(item.keyScore) }) }}</q-tooltip>
                            </div>
                            <div class="mini-bar-wrap">
                                <div class="mini-bar bg-purple-4" :style="{ width: item.energyScore + '%' }"></div>
                                <q-tooltip>{{ t('disc.tip.energyScoreVal', { v: Math.round(item.energyScore) }) }}</q-tooltip>
                            </div>
                        </div>
                    </div>
                    <div v-else class="breakdown-box q-mr-md text-right text-caption text-grey-6">
                        Critérios
                        <q-tooltip>{{ t('disc.tip.filtersOnly') }}</q-tooltip>
                    </div>

                    <!-- Actions -->
                    <div class="row no-wrap items-center q-gutter-xs" @click.stop>
                        <q-btn
                            v-if="state.positiveSeeds.length > 0 && item.available"
                            flat dense round size="sm" icon="mdi-swap-horizontal" color="amber-4"
                            @click="testMix(state.positiveSeeds[0].path, item.path)"
                        >
                            <q-tooltip>{{ t('discovery.testMix') }}</q-tooltip>
                        </q-btn>
                        <q-btn flat dense round size="sm" icon="mdi-plus-circle-outline" color="positive" @click="refineResultSeed(item, 'pos')">
                            <q-tooltip>{{ t('discovery.moreLikeThis') }}</q-tooltip>
                        </q-btn>
                        <q-btn flat dense round size="sm" icon="mdi-minus-circle-outline" color="negative" @click="refineResultSeed(item, 'neg')">
                            <q-tooltip>{{ t('discovery.lessLikeThis') }}</q-tooltip>
                        </q-btn>
                        <q-btn flat dense round size="sm" icon="mdi-playlist-plus" color="grey-4">
                            <q-tooltip>{{ t('playlists.addToPlaylist') }}</q-tooltip>
                            <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, [item.path])" />
                        </q-btn>
                    </div>
                </div>
            </div>
        </q-scroll-area>

        <!-- BODY: JOURNEY RESULTS -->
        <q-scroll-area v-else-if="state.mode === 'journey'" class="col">
            <div v-if="state.loading" class="row flex-center q-pa-xl">
                <q-circular-progress indeterminate color="primary" size="42px" />
            </div>
            <div v-else-if="state.journeySteps.length === 0" class="column flex-center text-grey-6 q-pa-xl">
                <q-icon name="mdi-map-marker-path" size="56px" class="q-mb-sm text-grey-7" />
                <div class="text-body1 text-center">{{ t('discovery.startTrack') }}</div>
            </div>
            <div v-else class="disc-results-list">
                <!-- Locked slots that were ignored -->
                <q-banner v-if="state.journeyWarnings.length" dense rounded class="bg-darker text-amber-4 q-mb-sm text-caption">
                    <template #avatar><q-icon name="mdi-lock-alert" color="amber-4" /></template>
                    <div v-for="w in state.journeyWarnings" :key="w.index + w.path">
                        {{ t('disc.lockWarn.' + w.reason, { n: w.index + 1, file: w.path.split(/[\\/]/).pop() ?? '' }) }}
                    </div>
                </q-banner>
                <!-- Energy & BPM Curve SVG -->
                <div class="journey-chart q-pa-sm q-mb-sm rounded-borders bg-darker">
                    <div class="row items-center justify-between q-mb-xs">
                        <span class="text-caption text-weight-bold text-grey-3">{{ t('discovery.curveTitle') }}</span>
                        <div class="row items-center q-gutter-sm text-caption">
                            <span class="text-amber-4">● BPM ({{ journeyBpmRange }})</span>
                            <span class="text-primary">● {{ t('disc.energy') }}</span>
                        </div>
                    </div>
                    <svg viewBox="0 0 600 84" class="full-width" style="height: 84px;">
                        <polyline
                            fill="none"
                            stroke="#00d2bf"
                            stroke-width="2"
                            stroke-dasharray="4 3"
                            :points="journeyEnergySvgPoints"
                        />
                        <polyline
                            fill="none"
                            stroke="#ffb300"
                            stroke-width="2.5"
                            :points="journeySvgPoints"
                        />
                        <circle
                            v-for="(pt, pi) in journeyChartDots"
                            :key="'dot-' + pi"
                            :cx="pt.x"
                            :cy="pt.bpmY"
                            r="3.2"
                            fill="#ffb300"
                        >
                            <title>#{{ pi + 1 }} {{ pt.label }}</title>
                        </circle>
                    </svg>
                </div>

                <div class="q-gutter-y-xs">
                    <template v-for="(step, idx) in state.journeySteps" :key="step.track.trackId + '-' + idx">
                        <!-- Transition Pair Badge (A -> B) -->
                        <div v-if="idx > 0" class="row items-center justify-center q-py-xs">
                            <div class="transition-connector row items-center q-gutter-xs q-px-sm py-0 rounded-borders monospace text-caption">
                                <q-icon name="mdi-arrow-down" size="13px" color="grey-5" />
                                <span v-if="step.bpmDelta !== null" class="text-amber-4">
                                    {{ step.bpmDelta >= 0 ? '+' : '' }}{{ Number(step.bpmDelta.toFixed(1)) }} BPM
                                </span>
                                <span class="text-grey-6">•</span>
                                <span class="text-pink-4">{{ step.keyRelation }}</span>
                                <span class="text-grey-6">•</span>
                                <span class="text-cyan-4">{{ t('disc.soundPct', { v: Math.round(step.track.sonicSimilarity) }) }}</span>
                                <span class="text-grey-6">•</span>
                                <span :class="step.transitionScore >= 75 ? 'text-positive' : step.transitionScore >= 55 ? 'text-amber-4' : 'text-negative'">
                                    {{ Math.round(step.transitionScore) }}%
                                </span>
                            </div>
                        </div>

                        <div
                            :data-disc-idx="idx"
                            class="disc-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                            :class="{
                                'disc-row-playing': $1t.player.value.path === step.track.path,
                                'disc-row-focused': focusedIndex === idx,
                                'disc-row-locked': !!state.journeyLocked[idx]
                            }"
                            @click="focusedIndex = idx"
                        >
                            <q-badge color="primary" text-color="black" class="q-mr-sm text-weight-bold">{{ step.stepIndex }}</q-badge>
                            <q-btn
                                flat round dense size="sm"
                                :icon="$1t.player.value.path === step.track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                                :color="$1t.player.value.path === step.track.path ? 'primary' : 'grey-4'"
                                @click.stop="togglePlay(step.track.path)"
                            />
                            <div class="col q-mx-sm" style="min-width: 0;">
                                <div class="text-body2 text-grey-2 ellipsis">{{ step.track.title || step.track.filename }}</div>
                                <div class="text-caption text-grey-5 ellipsis">
                                    {{ step.track.artist || '—' }}
                                    <span v-if="step.track.energy != null" class="text-purple-4 q-ml-xs">• E{{ Math.round(step.track.energy * 100) }}</span>
                                </div>
                            </div>

                            <div class="text-right q-mr-sm monospace">
                                <span class="text-caption text-amber-4">{{ step.track.bpm ? Math.round(step.track.bpm) : '—' }} BPM</span>
                            </div>

                            <q-chip dense color="dark" text-color="pink-4" class="q-mr-sm monospace">
                                {{ step.track.key || '—' }}
                            </q-chip>

                            <!-- Lock & Alternatives & Test Mix -->
                            <div class="row no-wrap items-center q-gutter-xs" @click.stop>
                                <q-btn
                                    v-if="idx > 0 && !(state.endTrack && idx === state.journeySteps.length - 1)"
                                    flat dense round size="sm"
                                    :icon="state.journeyLocked[idx] ? 'mdi-lock' : 'mdi-lock-open-outline'"
                                    :color="state.journeyLocked[idx] ? 'amber-4' : 'grey-5'"
                                    @click="toggleJourneyLock(idx, step.track.path)"
                                >
                                    <q-tooltip>{{ state.journeyLocked[idx] ? t('discovery.unlockTrack') : t('discovery.lockTrack') }}</q-tooltip>
                                </q-btn>
                                <q-btn
                                    v-if="idx > 0 && !(state.endTrack && idx === state.journeySteps.length - 1)"
                                    flat dense round size="sm"
                                    icon="mdi-swap-vertical"
                                    :color="state.journeyAlternativesSlot === idx ? 'primary' : 'grey-4'"
                                    @click="openJourneyAlternatives(idx)"
                                >
                                    <q-tooltip>{{ t('discovery.alternatives') }}</q-tooltip>
                                </q-btn>
                                <q-btn
                                    v-if="idx > 0"
                                    flat dense round size="sm" icon="mdi-swap-horizontal" color="amber-4"
                                    @click="testMix(state.journeySteps[idx - 1].track.path, step.track.path)"
                                >
                                    <q-tooltip>{{ t('discovery.testMix') }}</q-tooltip>
                                </q-btn>
                            </div>
                        </div>

                        <!-- Inline Alternatives Drawer for Slot -->
                        <div v-if="state.journeyAlternativesSlot === idx" class="alt-drawer q-pa-sm q-ml-lg rounded-borders">
                            <div class="row items-center justify-between q-mb-xs">
                                <span class="text-caption text-weight-bold text-primary">{{ t('discovery.alternativesFor') }}{{ idx + 1 }}</span>
                                <q-btn flat round dense size="xs" icon="mdi-close" color="grey-5" @click="state.journeyAlternativesSlot = null" />
                            </div>
                            <div v-if="state.journeyAlternativesLoading" class="row flex-center q-pa-sm">
                                <q-circular-progress indeterminate color="primary" size="22px" />
                            </div>
                            <div v-else-if="state.journeyAlternatives.length === 0" class="text-caption text-grey-5">
                                {{ t('discovery.noAlternatives') }}
                            </div>
                            <div v-else class="q-gutter-y-xs">
                                <div
                                    v-for="alt in state.journeyAlternatives"
                                    :key="'alt-' + alt.track.trackId"
                                    class="alt-row row items-center no-wrap q-px-xs q-py-xs rounded-borders cursor-pointer"
                                    @click="applyJourneyAlternative(idx, alt)"
                                >
                                    <q-btn
                                        flat round dense size="xs"
                                        :icon="$1t.player.value.path === alt.track.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                                        color="grey-4"
                                        @click.stop="playTrackNow(alt.track.path)"
                                    />
                                    <div class="col q-mx-xs" style="min-width: 0;">
                                        <div class="text-caption text-grey-2 ellipsis">{{ alt.track.title || alt.track.filename }}</div>
                                        <div class="text-caption text-grey-5 ellipsis">{{ alt.track.artist || '—' }}</div>
                                    </div>
                                    <div class="text-caption monospace text-amber-4 q-mr-sm">
                                        {{ alt.track.bpm ? Math.round(alt.track.bpm) : '—' }} BPM
                                    </div>
                                    <div class="text-caption monospace text-pink-4 q-mr-sm">{{ alt.track.key || '—' }}</div>
                                    <q-badge color="dark" text-color="primary" class="monospace q-mr-xs">{{ Math.round(alt.track.score) }}%</q-badge>
                                </div>
                            </div>
                        </div>
                    </template>
                </div>
            </div>
        </q-scroll-area>

        <!-- BODY: 2D GALAXY MAP -->
        <div v-else-if="state.mode === 'galaxy'" class="col relative-position galaxy-wrap">
            <canvas
                ref="galaxyCanvas"
                class="full-width full-height galaxy-canvas"
                @mousedown="onGalaxyMouseDown"
                @mousemove="onGalaxyMouseMove"
                @mouseup="onGalaxyMouseUp"
                @contextmenu.prevent="onGalaxyRightClick"
                @wheel.prevent="onGalaxyWheel"
            ></canvas>
            <div v-if="hoverPoint" class="galaxy-tooltip q-pa-xs rounded-borders" :style="{ left: hoverScreen.x + 14 + 'px', top: hoverScreen.y + 14 + 'px' }">
                <div class="text-caption text-weight-bold text-grey-1">{{ hoverPoint.title || '—' }}</div>
                <div class="text-caption text-grey-4">{{ hoverPoint.artist || '—' }}</div>
                <div class="text-caption text-primary monospace">
                    {{ hoverPoint.bpm ? Math.round(hoverPoint.bpm) + ' BPM' : '' }} {{ hoverPoint.key || '' }} {{ hoverPoint.genre ? '• ' + hoverPoint.genre : '' }}
                    <span v-if="hoverPoint.similarity != null" class="text-amber-4 q-ml-xs">• {{ t('disc.simPct', { v: Math.round(hoverPoint.similarity) }) }}</span>
                </div>
            </div>
        </div>

        <!-- BODY: VIBE / AUTO-CLUSTERS -->
        <q-scroll-area v-else class="col">
            <div v-if="state.clustersLoading" class="row flex-center q-pa-xl">
                <q-circular-progress indeterminate color="primary" size="42px" />
            </div>
            <div v-else-if="state.clusters.length === 0" class="column flex-center text-grey-6 q-pa-xl">
                <q-icon name="mdi-shape-outline" size="56px" class="q-mb-sm text-grey-7" />
                <div class="text-body1 text-center" style="max-width: 440px;">{{ t('discovery.clustersEmpty') }}</div>
            </div>
            <div v-else class="disc-results-list">
                <!-- Cluster Island Cards -->
                <div class="row q-gutter-sm q-mb-md">
                    <div
                        v-for="cl in state.clusters"
                        :key="'cl-' + cl.clusterId"
                        class="cluster-card q-pa-sm rounded-borders cursor-pointer"
                        :class="{ 'cluster-card-active': state.selectedClusterId === cl.clusterId }"
                        @click="state.selectedClusterId = cl.clusterId"
                    >
                        <div class="row items-center justify-between no-wrap q-mb-xs">
                            <span class="text-caption text-weight-bold text-primary">Cluster {{ cl.clusterId }}</span>
                            <q-badge color="dark" text-color="grey-3" class="monospace">{{ cl.trackCount }}</q-badge>
                        </div>
                        <div class="text-body2 text-grey-2 text-weight-medium ellipsis">{{ cl.label }}</div>
                        <div class="row items-center justify-between q-mt-xs text-caption text-grey-5">
                            <span>
                                <span v-if="cl.avgEnergy != null">E{{ Math.round(cl.avgEnergy * 100) }}</span>
                                <span v-if="cl.topKeys.length"> • {{ cl.topKeys.join(', ') }}</span>
                            </span>
                            <q-btn
                                flat dense no-caps size="xs" color="primary" icon="mdi-playlist-plus"
                                @click.stop="saveClusterAsPlaylist(cl)"
                            >
                                <q-tooltip>{{ t('discovery.saveClusterPlaylist') }}</q-tooltip>
                            </q-btn>
                        </div>
                    </div>
                </div>

                <!-- Selected Cluster Tracks -->
                <template v-if="selectedCluster">
                    <div class="row items-center justify-between q-mb-xs">
                        <div class="text-subtitle2 text-grey-2">
                            Cluster {{ selectedCluster.clusterId }}: {{ selectedCluster.label }} ({{ selectedCluster.trackCount }})
                        </div>
                        <q-btn
                            outline dense no-caps size="sm" color="primary" icon="mdi-playlist-plus"
                            :label="t('discovery.saveClusterPlaylist')"
                            @click="saveClusterAsPlaylist(selectedCluster)"
                        />
                    </div>
                    <div class="q-gutter-y-xs">
                        <div
                            v-for="(item, idx) in selectedCluster.tracks"
                            :key="'ct-' + item.trackId"
                            :data-disc-idx="idx"
                            class="disc-row row items-center no-wrap q-px-sm q-py-xs rounded-borders cursor-pointer"
                            :class="{
                                'disc-row-playing': $1t.player.value.path === item.path,
                                'disc-row-focused': focusedIndex === idx
                            }"
                            @click="focusedIndex = idx"
                        >
                            <q-btn
                                flat round dense size="sm"
                                :icon="$1t.player.value.path === item.path && $1t.player.value.playing ? 'mdi-pause' : 'mdi-play'"
                                :color="$1t.player.value.path === item.path ? 'primary' : 'grey-4'"
                                @click.stop="togglePlay(item.path)"
                            />
                            <span class="text-caption text-grey-6 monospace q-mx-xs" style="width: 24px;">{{ idx + 1 }}</span>
                            <div class="col q-mr-sm" style="min-width: 0;">
                                <div class="text-body2 text-grey-2 ellipsis">{{ item.title || item.filename }}</div>
                                <div class="text-caption text-grey-5 ellipsis">{{ item.artist || '—' }} <span v-if="item.genre">• {{ item.genre }}</span></div>
                            </div>
                            <div class="text-right q-mr-md monospace" style="width: 76px;">
                                <div class="text-caption text-amber-4">{{ item.bpm ? Math.round(item.bpm) : '—' }} BPM</div>
                                <div class="text-caption text-pink-4">{{ item.key || '—' }}</div>
                            </div>
                            <q-badge color="dark" text-color="primary" class="monospace q-mr-sm">{{ Math.round(item.sonicSimilarity) }}%</q-badge>
                            <q-btn flat dense round size="sm" icon="mdi-plus-circle-outline" color="positive" @click.stop="addResultAsSeed(item)">
                                <q-tooltip>{{ t('discovery.addPos') }}</q-tooltip>
                            </q-btn>
                            <q-btn flat dense round size="sm" icon="mdi-playlist-plus" color="grey-4" @click.stop>
                                <PlaylistAddMenu anchor="bottom right" self="top right" @select="(pid) => $1t.playlists.addTracks(pid, [item.path])" />
                            </q-btn>
                        </div>
                    </div>
                </template>
            </div>
        </q-scroll-area>
    </div>

    <!-- Playlist Tree Picker Dialog -->
    <DiscoveryPlaylistTreeDialog
        v-model="playlistTreeDialog"
        :selected-id="state.seedPlaylistId"
        @select="(id) => state.seedPlaylistId = id"
    />

    <!-- Wide Track Picker Dialog -->
    <DiscoveryTrackPickerDialog
        v-model="trackPickerDialog"
        :mode="trackPickerMode"
        @pick-seed="addSeed"
        @pick-seeds-batch="(list) => addTracksToDiscoverySeeds(list, 'pos')"
        @pick-journey="setJourneyEndpoint"
        @pick-galaxy="setGalaxyRefTrack"
        @use-player="useCurrentPlayerTrack(trackPickerMode)"
    />
</div>
</template>

<script lang="ts" setup>
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { playlistState } from '../scripts/playlists';
import { playbackOpt } from '../scripts/playbackOptions';
import {
    addTracksToDiscoverySeeds,
    discoveryState,
    DiscoveryTrackResult,
    DiscoveryTrackSummary,
    GalaxyPoint,
    getPlaylistBreadcrumb,
    JourneyAlternative,
    registerDiscoveryEvents,
    VibeCluster,
} from '../scripts/discovery';
import PlaylistAddMenu from '../components/PlaylistAddMenu.vue';
import DiscoveryPlaylistTreeDialog from '../components/DiscoveryPlaylistTreeDialog.vue';
import DiscoveryTrackPickerDialog from '../components/DiscoveryTrackPickerDialog.vue';

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const state = discoveryState;

const CAMELOT_KEYS = [
    '1A', '2A', '3A', '4A', '5A', '6A', '7A', '8A', '9A', '10A', '11A', '12A',
    '1B', '2B', '3B', '4B', '5B', '6B', '7B', '8B', '9B', '10B', '11B', '12B',
];

const discRootHeight = ref('calc(100vh - 210px)');
const sidebarWidth = ref<number>(loadSidebarWidth());
let layoutResizeObserver: ResizeObserver | null = null;

function loadSidebarWidth(): number {
    try {
        const v = Number(localStorage.getItem('waxlab_discovery_sidebar_w'));
        if (v >= 230 && v <= 440) return v;
    } catch {}
    return 280;
}

function startSidebarResize(ev: MouseEvent) {
    const startX = ev.clientX;
    const startW = sidebarWidth.value;
    const onMove = (e: MouseEvent) => {
        const next = Math.max(230, Math.min(440, startW + (e.clientX - startX)));
        sidebarWidth.value = next;
    };
    const onUp = () => {
        window.removeEventListener('mousemove', onMove);
        window.removeEventListener('mouseup', onUp);
        try { localStorage.setItem('waxlab_discovery_sidebar_w', String(sidebarWidth.value)); } catch {}
    };
    window.addEventListener('mousemove', onMove);
    window.addEventListener('mouseup', onUp);
}

function updateDiscRootHeight() {
    const header = document.querySelector('.q-header') as HTMLElement | null;
    const footer = document.querySelector('.q-footer') as HTMLElement | null;
    const headerH = header?.getBoundingClientRect().height ?? 66;
    const footerH = footer?.getBoundingClientRect().height ?? 0;
    const h = Math.max(320, Math.floor(window.innerHeight - headerH - footerH));
    discRootHeight.value = `${h}px`;
}

const seedSearchQuery = ref('');
const journeySearchQuery = ref('');
const galaxySearchQuery = ref('');
const searchSuggestions = ref<DiscoveryTrackSummary[]>([]);
const journeySuggestions = ref<DiscoveryTrackSummary[]>([]);
const galaxySuggestions = ref<DiscoveryTrackSummary[]>([]);
const selectedPaths = ref<string[]>([]);
const focusedIndex = ref<number>(0);
const playlistTreeDialog = ref(false);
const trackPickerDialog = ref(false);
const trackPickerMode = ref<'seeds' | 'journey' | 'galaxy'>('seeds');

const seedPlaylistLabel = computed(() =>
    getPlaylistBreadcrumb(state.seedPlaylistId, playlistState.value.nodes),
);

function openTrackPicker(m: 'seeds' | 'journey' | 'galaxy') {
    trackPickerMode.value = m;
    trackPickerDialog.value = true;
}

function getPlayerTrackSummary(): DiscoveryTrackSummary | null {
    const p = $1t.player.value.path;
    if (!p) return null;
    const plTrack = playlistState.value.tracks.find(t => t.path === p);
    const qtTrack = $1t.quickTag.value.tracks.find(t => t.path === p);
    const filename = p.split(/[\\/]/).pop() || p;
    return {
        trackId: plTrack?.trackId || p,
        path: p,
        filename,
        artist: plTrack?.artist || qtTrack?.artists?.join(', ') || $1t.player.value.artists?.join(', ') || '',
        title: plTrack?.title || qtTrack?.title || $1t.player.value.title || filename,
        genre: plTrack?.genre || qtTrack?.genres?.[0] || '',
        bpm: plTrack?.bpm ?? qtTrack?.bpm ?? null,
        key: plTrack?.key ?? qtTrack?.key ?? null,
        energy: null,
        durationSec: plTrack?.durationSec ?? 0,
    };
}

function useCurrentPlayerTrack(m: 'seeds' | 'journey' | 'galaxy') {
    const tr = getPlayerTrackSummary();
    if (!tr) return;
    if (m === 'seeds') {
        addSeed(tr, 'pos');
    } else if (m === 'journey') {
        setJourneyEndpoint(tr, state.startTrack ? 'end' : 'start');
    } else {
        setGalaxyRefTrack(tr);
    }
}

let searchMode: 'seeds' | 'journey' | 'galaxy' = 'seeds';
let searchTimer: any = null;
let mixTimer: any = null;

const playlistOptions = computed(() =>
    playlistState.value.nodes
        .filter(n => n.kind !== 'folder')
        .map(n => ({ label: n.name, value: n.nodeId })),
);

function onSearchInput(val: string | number | null) {
    searchMode = 'seeds';
    clearTimeout(searchTimer);
    const q = String(val || '').trim();
    if (q.length < 2) {
        searchSuggestions.value = [];
        return;
    }
    searchTimer = setTimeout(() => {
        $1t.send('discoveryTrackSearch', { query: q, limit: 15 });
    }, 180);
}

function onJourneySearchInput(val: string | number | null) {
    searchMode = 'journey';
    clearTimeout(searchTimer);
    const q = String(val || '').trim();
    if (q.length < 2) {
        journeySuggestions.value = [];
        return;
    }
    searchTimer = setTimeout(() => {
        $1t.send('discoveryTrackSearch', { query: q, limit: 15 });
    }, 180);
}

function onGalaxySearchInput(val: string | number | null) {
    searchMode = 'galaxy';
    clearTimeout(searchTimer);
    const q = String(val || '').trim();
    if (q.length < 2) {
        galaxySuggestions.value = [];
        return;
    }
    searchTimer = setTimeout(() => {
        $1t.send('discoveryTrackSearch', { query: q, limit: 15 });
    }, 180);
}

function clearSuggestions(which: 'seeds' | 'journey' | 'galaxy') {
    clearTimeout(searchTimer);
    if (which === 'seeds') searchSuggestions.value = [];
    else if (which === 'journey') journeySuggestions.value = [];
    else galaxySuggestions.value = [];
}

function clearSearch(which: 'seeds' | 'journey' | 'galaxy') {
    clearSuggestions(which);
    if (which === 'seeds') {
        seedSearchQuery.value = '';
    } else if (which === 'journey') {
        journeySearchQuery.value = '';
    } else {
        galaxySearchQuery.value = '';
    }
}

function onDiscoveryKeyDown(ev: KeyboardEvent) {
    if (ev.key === 'Escape') {
        clearTimeout(searchTimer);
        searchSuggestions.value = [];
        journeySuggestions.value = [];
        galaxySuggestions.value = [];
        return;
    }

    const active = document.activeElement as HTMLElement | null;
    const tag = active?.tagName?.toUpperCase() || '';
    if (tag === 'INPUT' || tag === 'TEXTAREA' || active?.isContentEditable) return;
    if (document.querySelector('.q-dialog')) return;

    const code = ev.code;
    const key = ev.key;

    if (state.mode === 'galaxy') {
        if (code === 'Space' && $1t.player.value.path) {
            ev.preventDefault();
            ev.stopPropagation();
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
        }
        return;
    }

    const list = state.mode === 'seeds'
        ? state.results
        : state.mode === 'journey'
            ? state.journeySteps.map(s => s.track)
            : (selectedCluster.value?.tracks || []);
    if (list.length === 0) {
        if (code === 'Space' && $1t.player.value.path) {
            ev.preventDefault();
            ev.stopPropagation();
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
        }
        return;
    }

    const mod = ev.ctrlKey || ev.metaKey;
    const plain = !mod && !ev.altKey;
    const step = (ev.altKey || mod) ? 10 : 1;
    const baseIdx = focusedIndex.value >= 0
        ? focusedIndex.value
        : list.findIndex(t => t.path === $1t.player.value.path);

    const isJ = code === 'KeyJ' || key === 'j' || key === 'J' || key === '∆' || (ev as any).keyCode === 74;
    const isK = code === 'KeyK' || key === 'k' || key === 'K' || key === '˚' || (ev as any).keyCode === 75;
    if (key === 'ArrowDown' || code === 'ArrowDown' || isJ) {
        ev.preventDefault();
        ev.stopPropagation();
        const next = Math.min(list.length - 1, Math.max(0, baseIdx + step));
        focusedIndex.value = next;
        scrollFocusedIntoView(next);
        const tr = list[next];
        if (tr?.available) loadTrackWithAutoplayState(tr.path);
    } else if (key === 'ArrowUp' || code === 'ArrowUp' || isK) {
        ev.preventDefault();
        ev.stopPropagation();
        const prev = Math.max(0, (baseIdx < 0 ? 0 : baseIdx) - step);
        focusedIndex.value = prev;
        scrollFocusedIntoView(prev);
        const tr = list[prev];
        if (tr?.available) loadTrackWithAutoplayState(tr.path);
    } else if (key === 'ArrowLeft' || (code === 'KeyH' && plain)) {
        ev.preventDefault();
        ev.stopPropagation();
        const pos = Math.max(0, ($1t.player.value.position || 0) - 10000);
        $1t.player.value.seek(pos);
    } else if (key === 'ArrowRight' || (code === 'KeyL' && plain)) {
        ev.preventDefault();
        ev.stopPropagation();
        const dur = $1t.player.value.duration || 0;
        const pos = Math.min(dur > 0 ? dur : Infinity, ($1t.player.value.position || 0) + 30000);
        $1t.player.value.seek(pos);
    } else if (code === 'Space') {
        ev.preventDefault();
        ev.stopPropagation();
        const cur = list[focusedIndex.value];
        if ($1t.player.value.path) {
            if ($1t.player.value.playing) $1t.player.value.pause();
            else $1t.player.value.play();
        } else if (cur?.available) {
            playTrackNow(cur.path);
        }
    } else if (key === 'Enter' && state.mode === 'seeds') {
        ev.preventDefault();
        ev.stopPropagation();
        const cur = list[focusedIndex.value];
        if (cur) {
            const idx = selectedPaths.value.indexOf(cur.path);
            if (idx >= 0) selectedPaths.value.splice(idx, 1);
            else selectedPaths.value.push(cur.path);
        }
    }
}

function scrollFocusedIntoView(idx: number) {
    nextTick(() => {
        const el = document.querySelector(`[data-disc-idx="${idx}"]`) as HTMLElement | null;
        el?.scrollIntoView({ block: 'nearest' });
    });
}

function loadTrackWithAutoplayState(path: string) {
    if (playbackOpt($1t.settings.value, 'continuePlayback') && $1t.player.value.playing) {
        playTrackNow(path);
    } else {
        $1t.player.value.loadTrack(path);
    }
}

function setGalaxyRefTrack(tr: DiscoveryTrackSummary) {
    clearTimeout(searchTimer);
    state.mapRefTrack = tr;
    state.mapColorBy = 'similarity';
    galaxySuggestions.value = [];
    galaxySearchQuery.value = '';
    loadGalaxyMap();
}

function clearGalaxyRefTrack() {
    state.mapRefTrack = null;
    loadGalaxyMap();
}

function addSeed(tr: DiscoveryTrackSummary, kind: 'pos' | 'neg') {
    clearTimeout(searchTimer);
    const target = kind === 'pos' ? state.positiveSeeds : state.negativeSeeds;
    if (!target.some(x => x.trackId === tr.trackId)) {
        target.push(tr);
    }
    searchSuggestions.value = [];
    seedSearchQuery.value = '';
}

function addResultAsSeed(item: DiscoveryTrackResult) {
    addSeed({
        trackId: item.trackId,
        path: item.path,
        filename: item.filename,
        artist: item.artist,
        title: item.title,
        genre: item.genre,
        bpm: item.bpm,
        key: item.key,
        energy: item.energy,
        durationSec: item.durationSec,
    }, 'pos');
}

function refineResultSeed(item: DiscoveryTrackResult, kind: 'pos' | 'neg') {
    const summary: DiscoveryTrackSummary = {
        trackId: item.trackId,
        path: item.path,
        filename: item.filename,
        artist: item.artist,
        title: item.title,
        genre: item.genre,
        bpm: item.bpm,
        key: item.key,
        energy: item.energy,
        durationSec: item.durationSec,
    };
    const other = kind === 'pos' ? 'neg' : 'pos';
    removeSeed(item.trackId, other);
    addSeed(summary, kind);
    runDiscoverySeeds();
}

function removeSeed(trackId: string, kind: 'pos' | 'neg') {
    if (kind === 'pos') {
        state.positiveSeeds = state.positiveSeeds.filter(x => x.trackId !== trackId);
    } else {
        state.negativeSeeds = state.negativeSeeds.filter(x => x.trackId !== trackId);
    }
}

function setJourneyEndpoint(tr: DiscoveryTrackSummary, which: 'start' | 'end') {
    clearTimeout(searchTimer);
    if (which === 'start') state.startTrack = tr;
    else state.endTrack = tr;
    journeySuggestions.value = [];
    journeySearchQuery.value = '';
}

function applyPreset(preset: 'sonic' | 'dj' | 'custom') {
    if (preset === 'sonic') {
        state.weights = { sonic: 100, bpm: 0, key: 0, energy: 0 };
        state.minSimilarity = 70;
        state.sortBy = 'sonic';
    } else if (preset === 'dj') {
        state.weights = { sonic: 55, bpm: 20, key: 17, energy: 8 };
        state.minSimilarity = 0;
        state.sortBy = 'score';
    }
}

function toggleCamelotKey(k: string) {
    const idx = state.allowedKeys.indexOf(k);
    if (idx >= 0) state.allowedKeys.splice(idx, 1);
    else state.allowedKeys.push(k);
}

function runDiscoverySeeds() {
    state.loading = true;
    state.error = null;
    selectedPaths.value = [];
    $1t.send('discoveryBySeeds', {
        query: {
            positivePaths: state.positiveSeeds.map(s => s.path),
            negativePaths: state.negativeSeeds.map(s => s.path),
            playlistNodeId: state.seedPlaylistId || null,
            excludeInAnyPlaylist: state.excludeInAnyPlaylist,
            weights: { ...state.weights },
            bpmMin: state.bpmMin || null,
            bpmMax: state.bpmMax || null,
            allowHalfDoubleBpm: state.allowHalfDoubleBpm,
            allowedKeys: [...state.allowedKeys],
            genreFilter: state.genreFilter,
            minSimilarity: state.minSimilarity > 0 ? state.minSimilarity : null,
            sortBy: state.sortBy,
            limit: state.seedsLimit,
        },
    });
}

function runJourney() {
    if (!state.startTrack) return;
    state.loading = true;
    state.error = null;
    state.journeyAlternativesSlot = null;
    const lockedSlots = Object.entries(state.journeyLocked)
        .map(([index, path]) => ({ index: Number(index), path }))
        .filter(x => Number.isFinite(x.index) && x.index > 0 && x.index < state.journeyStepsCount && !!x.path);
    $1t.send('discoveryJourney', {
        query: {
            startPath: state.startTrack.path,
            endPath: state.endTrack?.path || null,
            steps: state.journeyStepsCount,
            maxBpmStep: state.maxBpmStep,
            preferCompatibleKey: state.preferCompatibleKey,
            energyArc: state.energyArc,
            matchMode: state.journeyMatchMode,
            minSimilarity: state.journeyMinSimilarity > 0 ? state.journeyMinSimilarity : null,
            lockedSlots,
        },
    });
}

function toggleJourneyLock(idx: number, path: string) {
    if (state.journeyLocked[idx]) {
        delete state.journeyLocked[idx];
    } else {
        state.journeyLocked[idx] = path;
    }
}

function openJourneyAlternatives(idx: number) {
    if (state.journeyAlternativesSlot === idx) {
        state.journeyAlternativesSlot = null;
        return;
    }
    const prevStep = state.journeySteps[idx - 1];
    const nextStep = state.journeySteps[idx + 1];
    state.journeyAlternativesSlot = idx;
    state.journeyAlternativesLoading = true;
    state.journeyAlternatives = [];
    $1t.send('discoveryJourneyAlternatives', {
        query: {
            prevPath: prevStep?.track.path || null,
            nextPath: nextStep?.track.path || null,
            excludePaths: state.journeySteps.map(s => s.track.path),
            maxBpmStep: state.maxBpmStep,
            preferCompatibleKey: state.preferCompatibleKey,
            matchMode: state.journeyMatchMode,
            minSimilarity: state.journeyMinSimilarity > 0 ? state.journeyMinSimilarity : null,
            limit: 5,
        },
    });
}

function applyJourneyAlternative(idx: number, alt: JourneyAlternative) {
    const cur = state.journeySteps[idx];
    if (!cur) return;
    state.journeySteps[idx] = {
        ...cur,
        track: alt.track,
        bpmDelta: alt.prevBpmDelta,
        keyRelation: alt.prevKeyRelation,
        transitionScore: alt.transitionScore,
    };
    const next = state.journeySteps[idx + 1];
    if (next) {
        state.journeySteps[idx + 1] = {
            ...next,
            bpmDelta: alt.nextBpmDelta,
            keyRelation: alt.nextKeyRelation,
            track: {
                ...next.track,
                sonicSimilarity: alt.nextSonic,
            },
        };
    }
    if (state.journeyLocked[idx]) {
        state.journeyLocked[idx] = alt.track.path;
    }
    state.journeyAlternativesSlot = null;
}

const selectedCluster = computed<VibeCluster | null>(() => {
    if (state.clusters.length === 0) return null;
    return state.clusters.find(c => c.clusterId === state.selectedClusterId) || state.clusters[0];
});

function runClusters() {
    state.clustersLoading = true;
    state.error = null;
    $1t.send('discoveryClusters', {
        query: {
            numClusters: state.clustersNum > 0 ? state.clustersNum : null,
            genreFilter: state.genreFilter,
        },
    });
}

function saveClusterAsPlaylist(cl: VibeCluster) {
    const paths = cl.tracks.map(t => t.path);
    if (!paths.length) return;
    const defaultName = `Cluster ${cl.clusterId}: ${cl.label}`;
    $1t.playlists.createPlaylistWithTracks({ name: defaultName }, paths);
    $q.notify({ message: `${defaultName} (${paths.length})`, color: 'primary', textColor: 'black', timeout: 2200 });
}

function selectTop20() {
    selectedPaths.value = state.results.slice(0, 20).map(r => r.path);
}

function savePathsAsPlaylist(paths: string[]) {
    if (!paths.length) return;
    $q.dialog({
        title: t('discovery.savePlaylist'),
        dark: true,
        color: 'primary',
        class: 'bg-darker text-grey-2',
        prompt: {
            model: `Discovery ${new Date().toLocaleDateString()}`,
            type: 'text',
            label: t('discovery.newPlaylistPrompt'),
            outlined: true,
            dark: true,
            color: 'primary',
        },
        ok: {
            color: 'primary',
            textColor: 'black',
            noCaps: true,
        },
        cancel: {
            flat: true,
            color: 'grey-4',
            noCaps: true,
        },
    }).onOk((name: string) => {
        if (!name?.trim()) return;
        $1t.playlists.createPlaylistWithTracks({ name: name.trim() }, paths);
        $q.notify({ message: `${name.trim()} (${paths.length})`, color: 'primary', textColor: 'black', timeout: 2200 });
    });
}

function togglePlay(path: string) {
    if ($1t.player.value.path === path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
    } else {
        $1t.player.value.loadTrack(path);
    }
}

function playTrackNow(path: string) {
    if ($1t.player.value.path === path) {
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
        return;
    }
    $1t.player.value.wasPlaying = true;
    $1t.player.value.loadTrack(path);
    setTimeout(() => {
        if ($1t.player.value.path === path && !$1t.player.value.playing) {
            $1t.player.value.play();
        }
    }, 120);
}

function testMix(fromPath: string, toPath: string) {
    clearTimeout(mixTimer);
    $1t.player.value.loadTrack(fromPath);
    setTimeout(() => {
        const dur = $1t.player.value.duration || 180;
        $1t.player.value.seek(Math.max(0, dur - 22000));
    }, 350);
    mixTimer = setTimeout(() => {
        $1t.player.value.loadTrack(toPath);
        setTimeout(() => {
            $1t.player.value.seek(15000);
        }, 350);
    }, 8000);
}

const journeyChartDots = computed(() => {
    const steps = state.journeySteps;
    if (steps.length < 2) return [];
    const bpms = steps.map(s => s.track.bpm || 120);
    const minB = Math.min(...bpms) - 2;
    const maxB = Math.max(...bpms) + 2;
    const span = Math.max(1, maxB - minB);
    return steps.map((s, i) => {
        const x = Number(((i / (steps.length - 1)) * 580 + 10).toFixed(1));
        const b = s.track.bpm || 120;
        const bpmY = Number((74 - ((b - minB) / span) * 60).toFixed(1));
        const e = s.track.energy ?? 0.5;
        const energyY = Number((74 - Math.min(1, Math.max(0, e)) * 60).toFixed(1));
        const label = `${s.track.title || s.track.filename} (${Math.round(b)} BPM · E${Math.round(e * 100)})`;
        return { x, bpmY, energyY, label };
    });
});

const journeySvgPoints = computed(() =>
    journeyChartDots.value.map(d => `${d.x},${d.bpmY}`).join(' '),
);

const journeyEnergySvgPoints = computed(() =>
    journeyChartDots.value.map(d => `${d.x},${d.energyY}`).join(' '),
);

const journeyBpmRange = computed(() => {
    const bpms = state.journeySteps.map(s => s.track.bpm).filter((b): b is number => !!b && b > 0);
    if (!bpms.length) return '—';
    return `${Math.round(Math.min(...bpms))}–${Math.round(Math.max(...bpms))}`;
});

// ======================== 2D GALAXY MAP ========================
const galaxyCanvas = ref<HTMLCanvasElement | null>(null);
const hoverPoint = ref<GalaxyPoint | null>(null);
const hoverScreen = ref({ x: 0, y: 0 });
let mapZoom = 1;
let mapPan = { x: 0, y: 0 };
let lassoPoly: { x: number; y: number }[] = [];
let draggingMode: 'none' | 'lasso' | 'pan' = 'none';
let lastPanMouse = { x: 0, y: 0 };

const effectiveMapSeeds = computed(() => {
    if (state.mapRefTrack) return [state.mapRefTrack.path];
    if (state.positiveSeeds.length > 0) return state.positiveSeeds.map(s => s.path);
    if ($1t.player.value.path) return [$1t.player.value.path];
    return [];
});

let lastMapSeedKey = '';

function loadGalaxyMap() {
    state.mapLoading = true;
    const seeds = effectiveMapSeeds.value;
    lastMapSeedKey = `${seeds.join('|')}::${state.seedPlaylistId || ''}::${state.mapMinSimilarity}::${state.genreFilter}`;
    $1t.send('discoveryGalaxyMap', {
        query: {
            maxPoints: 2500,
            genreFilter: state.genreFilter,
            seedPaths: seeds,
            playlistNodeId: state.seedPlaylistId || null,
            minSimilarity: state.mapMinSimilarity > 0 ? state.mapMinSimilarity : null,
        },
    });
}

function onMapColorChange() {
    if (state.mapColorBy === 'similarity' && state.mapPoints.every(p => p.similarity == null)) {
        loadGalaxyMap();
    } else {
        drawGalaxy();
    }
}

function onModeChange(m: string) {
    if (m === 'galaxy') {
        const curKey = `${effectiveMapSeeds.value.join('|')}::${state.seedPlaylistId || ''}::${state.mapMinSimilarity}::${state.genreFilter}`;
        if (state.mapPoints.length === 0 || curKey !== lastMapSeedKey) {
            loadGalaxyMap();
        }
        nextTick(() => drawGalaxy());
    } else if (m === 'clusters' && state.clusters.length === 0 && !state.clustersLoading) {
        runClusters();
    }
}

function clearLasso() {
    lassoPoly = [];
    state.lassoPaths = [];
    drawGalaxy();
}

function pointColor(pt: GalaxyPoint): string {
    if (state.mapColorBy === 'similarity') {
        if (pt.similarity == null) return '#667085';
        const norm = Math.max(0, Math.min(1, (pt.similarity - 40) / 60));
        const hue = Math.round(180 - norm * 130); // cyan -> bright green/gold
        const light = Math.round(35 + norm * 35);
        return `hsl(${hue}, 88%, ${light}%)`;
    }
    if (state.mapColorBy === 'bpm') {
        const b = pt.bpm || 120;
        const norm = Math.max(0, Math.min(1, (b - 75) / 85));
        const hue = Math.round((1 - norm) * 220);
        return `hsl(${hue}, 82%, 60%)`;
    }
    if (state.mapColorBy === 'key') {
        const num = parseInt(String(pt.key || '0'), 10) || 0;
        const hue = (num * 30) % 360;
        return num > 0 ? `hsl(${hue}, 80%, 60%)` : '#667085';
    }
    // Genre hash
    const g = (pt.genre || 'unknown').toLowerCase();
    let hash = 0;
    for (let i = 0; i < g.length; i++) hash = (hash * 31 + g.charCodeAt(i)) | 0;
    return `hsl(${Math.abs(hash) % 360}, 72%, 60%)`;
}

function toScreen(pt: GalaxyPoint, w: number, h: number) {
    const pad = 28;
    const cx = w / 2 + mapPan.x;
    const cy = h / 2 + mapPan.y;
    const scale = (Math.min(w, h) / 2 - pad) * mapZoom;
    return {
        sx: cx + pt.x * scale,
        sy: cy - pt.y * scale,
    };
}

function drawGalaxy() {
    const canvas = galaxyCanvas.value;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    canvas.width = rect.width;
    canvas.height = rect.height;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    ctx.fillStyle = '#0e1014';
    ctx.fillRect(0, 0, canvas.width, canvas.height);

    const selectedSet = new Set(state.lassoPaths);
    const resultSet = new Set(state.results.map(r => r.path));
    const seedSet = new Set(effectiveMapSeeds.value);

    for (const pt of state.mapPoints) {
        const { sx, sy } = toScreen(pt, canvas.width, canvas.height);
        if (sx < -10 || sx > canvas.width + 10 || sy < -10 || sy > canvas.height + 10) continue;
        const isSel = selectedSet.has(pt.path);
        const isSeed = seedSet.has(pt.path);
        const isRes = resultSet.has(pt.path);
        ctx.beginPath();
        ctx.arc(sx, sy, isSeed ? 6 : isSel ? 5 : isRes ? 4.2 : 3.2, 0, Math.PI * 2);
        ctx.fillStyle = isSeed ? '#00d2bf' : isSel ? '#ffffff' : pointColor(pt);
        ctx.globalAlpha = isSel || isSeed || isRes ? 1 : 0.80;
        ctx.fill();
        if (isSeed) {
            ctx.strokeStyle = '#ffffff';
            ctx.lineWidth = 2;
            ctx.stroke();
        } else if (isSel) {
            ctx.strokeStyle = '#00d2bf';
            ctx.lineWidth = 1.5;
            ctx.stroke();
        } else if (isRes) {
            ctx.strokeStyle = '#ffd54f';
            ctx.lineWidth = 1.3;
            ctx.stroke();
        }
    }
    ctx.globalAlpha = 1;

    if (lassoPoly.length > 1) {
        ctx.beginPath();
        ctx.moveTo(lassoPoly[0].x, lassoPoly[0].y);
        for (let i = 1; i < lassoPoly.length; i++) ctx.lineTo(lassoPoly[i].x, lassoPoly[i].y);
        ctx.closePath();
        ctx.fillStyle = 'rgba(0, 210, 191, 0.14)';
        ctx.fill();
        ctx.strokeStyle = '#00d2bf';
        ctx.lineWidth = 1.5;
        ctx.stroke();
    }
}

function pointInPoly(x: number, y: number, poly: { x: number; y: number }[]) {
    let inside = false;
    for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
        const xi = poly[i].x, yi = poly[i].y;
        const xj = poly[j].x, yj = poly[j].y;
        const intersect = yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi + 1e-9) + xi;
        if (intersect) inside = !inside;
    }
    return inside;
}

function onGalaxyMouseDown(ev: MouseEvent) {
    const canvas = galaxyCanvas.value;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const x = ev.clientX - rect.left;
    const y = ev.clientY - rect.top;
    if (ev.altKey || ev.button === 1 || ev.button === 2) {
        draggingMode = 'pan';
        lastPanMouse = { x: ev.clientX, y: ev.clientY };
    } else {
        draggingMode = 'lasso';
        lassoPoly = [{ x, y }];
    }
}

function onGalaxyMouseMove(ev: MouseEvent) {
    const canvas = galaxyCanvas.value;
    if (!canvas) return;
    const rect = canvas.getBoundingClientRect();
    const x = ev.clientX - rect.left;
    const y = ev.clientY - rect.top;

    if (draggingMode === 'pan') {
        mapPan.x += ev.clientX - lastPanMouse.x;
        mapPan.y += ev.clientY - lastPanMouse.y;
        lastPanMouse = { x: ev.clientX, y: ev.clientY };
        drawGalaxy();
        return;
    }
    if (draggingMode === 'lasso') {
        lassoPoly.push({ x, y });
        drawGalaxy();
        return;
    }

    // Hover hit test
    let best: GalaxyPoint | null = null;
    let bestD = 100;
    for (const pt of state.mapPoints) {
        const { sx, sy } = toScreen(pt, canvas.width, canvas.height);
        const d = (sx - x) ** 2 + (sy - y) ** 2;
        if (d < bestD) {
            bestD = d;
            best = pt;
        }
    }
    hoverPoint.value = best;
    hoverScreen.value = { x, y };
}

function onGalaxyMouseUp() {
    const canvas = galaxyCanvas.value;
    if (draggingMode === 'lasso' && canvas && lassoPoly.length > 4) {
        const chosen: string[] = [];
        for (const pt of state.mapPoints) {
            const { sx, sy } = toScreen(pt, canvas.width, canvas.height);
            if (pointInPoly(sx, sy, lassoPoly)) {
                chosen.push(pt.path);
            }
        }
        state.lassoPaths = chosen;
    } else if (draggingMode === 'lasso' && hoverPoint.value) {
        playTrackNow(hoverPoint.value.path);
    }
    draggingMode = 'none';
    lassoPoly = [];
    drawGalaxy();
}

function onGalaxyRightClick() {
    if (!hoverPoint.value) return;
    setGalaxyRefTrack({
        trackId: hoverPoint.value.trackId,
        path: hoverPoint.value.path,
        filename: hoverPoint.value.title,
        artist: hoverPoint.value.artist,
        title: hoverPoint.value.title,
        genre: hoverPoint.value.genre,
        bpm: hoverPoint.value.bpm,
        key: hoverPoint.value.key,
        energy: hoverPoint.value.energy,
        durationSec: 0,
    });
}

function onGalaxyWheel(ev: WheelEvent) {
    const factor = ev.deltaY < 0 ? 1.12 : 0.89;
    mapZoom = Math.max(0.5, Math.min(8, mapZoom * factor));
    drawGalaxy();
}

watch(() => state.mapPoints, () => {
    if (state.mode === 'galaxy') nextTick(() => drawGalaxy());
});

onMounted(() => {
    updateDiscRootHeight();
    layoutResizeObserver = new ResizeObserver(() => {
        updateDiscRootHeight();
        if (state.mode === 'galaxy') drawGalaxy();
    });
    const header = document.querySelector('.q-header');
    const footer = document.querySelector('.q-footer');
    if (header) layoutResizeObserver.observe(header);
    if (footer) layoutResizeObserver.observe(footer);
    window.addEventListener('resize', updateDiscRootHeight);
    window.addEventListener('keydown', onDiscoveryKeyDown, true);

    $1t.playlists.loadTree();
    registerDiscoveryEvents((tracks) => {
        if (searchMode === 'seeds') searchSuggestions.value = tracks;
        else if (searchMode === 'journey') journeySuggestions.value = tracks;
        else galaxySuggestions.value = tracks;
    });
    $1t.onPlayerTrackEnded = () => {
        if (!playbackOpt($1t.settings.value, 'autoPlayNext')) return false;
        const list = state.mode === 'seeds'
            ? state.results
            : state.mode === 'journey'
                ? state.journeySteps.map(s => s.track)
                : (selectedCluster.value?.tracks || []);
        if (list.length === 0) return false;
        const curIdx = list.findIndex(tr => tr.path === $1t.player.value.path);
        const start = curIdx >= 0 ? curIdx + 1 : 0;
        for (let i = start; i < list.length; i++) {
            const next = list[i];
            if (next.available) {
                focusedIndex.value = i;
                scrollFocusedIntoView(i);
                playTrackNow(next.path);
                return true;
            }
        }
        return false;
    };
});

onUnmounted(() => {
    $1t.onPlayerTrackEnded = null;
    clearTimeout(mixTimer);
    layoutResizeObserver?.disconnect();
    layoutResizeObserver = null;
    window.removeEventListener('resize', updateDiscRootHeight);
    window.removeEventListener('keydown', onDiscoveryKeyDown, true);
});
</script>

<style scoped>
.discovery-page {
    overflow: hidden;
    min-height: 0;
}
.discovery-sidebar {
    flex-shrink: 0;
    min-width: 230px;
    max-width: 440px;
    min-height: 0;
    overflow: hidden;
    box-sizing: border-box;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
}
.discovery-sidebar :deep(.q-scrollarea__content),
.discovery-main :deep(.q-scrollarea__content) {
    width: 100% !important;
    min-width: 0 !important;
    max-width: 100% !important;
    box-sizing: border-box;
}
.disc-sidebar-inner {
    width: 100%;
    max-width: 100%;
    padding: 10px 18px 16px 10px;
    overflow-x: hidden;
    box-sizing: border-box;
    -webkit-user-select: none;
    user-select: none;
}
.discovery-sidebar :deep(*) {
    -webkit-user-select: none;
    user-select: none;
}
.discovery-sidebar :deep(input),
.discovery-sidebar :deep(textarea) {
    -webkit-user-select: text;
    user-select: text;
}
.disc-results-list {
    width: 100%;
    max-width: 100%;
    padding: 8px 18px 16px 10px;
    box-sizing: border-box;
}
.disc-sidebar-inner :deep(.q-toggle__label) {
    white-space: normal;
    line-height: 1.25;
}
.disc-mode-toggle :deep(.q-btn) {
    font-size: var(--fs-xs);
    padding: 4px 4px;
    min-width: 0;
}
.disc-resizer {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    width: 5px;
    cursor: col-resize;
    z-index: 10;
}
.disc-resizer:hover {
    background: rgba(0, 210, 191, 0.45);
}
.discovery-main {
    min-width: 0;
    min-height: 0;
    overflow: hidden;
}
.sidebar-header,
.discovery-toolbar {
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.playlist-pick-box {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.22);
    min-height: 36px;
}
.playlist-pick-box:hover {
    border-color: var(--q-primary);
}
.seed-suggestions {
    background: #14171d;
    border: 1px solid rgba(255, 255, 255, 0.12);
    max-height: 180px;
    overflow-y: auto;
}
.suggestion-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.camelot-grid {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: var(--space-2);
}
.camelot-pill {
    background: rgba(255, 255, 255, 0.05);
    border: 1px solid rgba(255, 255, 255, 0.12);
    color: #b0b7c3;
    border-radius: var(--radius-sm);
    font-size: var(--fs-xs);
    padding: 2px 0;
    cursor: pointer;
}
.camelot-pill-active {
    background: rgba(0, 210, 191, 0.22);
    border-color: var(--q-primary);
    color: #fff;
    font-weight: 700;
}
.disc-row {
    background: rgba(255, 255, 255, 0.025);
    border: 1px solid rgba(255, 255, 255, 0.05);
}
.disc-row:hover {
    background: rgba(255, 255, 255, 0.06);
}
.disc-row-playing {
    background: rgba(0, 210, 191, 0.12);
    border-color: rgba(0, 210, 191, 0.4);
}
.disc-row-focused {
    outline: 1px solid rgba(255, 255, 255, 0.35);
}
.disc-row-missing {
    opacity: 0.55;
}
.breakdown-box {
    width: 112px;
}
.mini-bar-wrap {
    flex: 1;
    height: 4px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: var(--radius-sm);
    overflow: hidden;
}
.mini-bar {
    height: 100%;
}
.galaxy-wrap {
    overflow: hidden;
    background: #0e1014;
}
.galaxy-canvas {
    display: block;
    cursor: crosshair;
}
.galaxy-tooltip {
    position: absolute;
    pointer-events: none;
    background: rgba(18, 21, 27, 0.94);
    border: 1px solid var(--q-primary);
    max-width: 260px;
    z-index: 20;
}
.transition-connector {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.06);
    font-size: var(--fs-xs);
}
.disc-row-locked {
    border-color: rgba(255, 193, 7, 0.45);
}
.alt-drawer {
    background: rgba(0, 210, 191, 0.05);
    border: 1px solid rgba(0, 210, 191, 0.25);
}
.alt-row {
    background: rgba(255, 255, 255, 0.03);
}
.alt-row:hover {
    background: rgba(255, 255, 255, 0.09);
}
.cluster-card {
    width: 220px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.08);
}
.cluster-card:hover {
    background: rgba(255, 255, 255, 0.06);
}
.cluster-card-active {
    background: rgba(0, 210, 191, 0.11);
    border-color: rgba(0, 210, 191, 0.55);
}
</style>
