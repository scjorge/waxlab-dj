<template>
<div class='text-center rn-root'>

    <!-- Sub-tabs: Perfis / Executar -->
    <q-tabs
        v-model='activeTab'
        dense
        active-color='primary'
        indicator-color='primary'
        align='center'
        class='bg-darker text-grey-5 rn-subtabs'
        v-if='!$1t.lock.value.locked'
    >
        <q-tab name='profiles' icon='mdi-tune-variant' :label='t("at.tabProfiles")' />
        <q-tab name='run' icon='mdi-play-circle-outline' :label='t("at.tabRun")' />
    </q-tabs>

    <!-- TAB: PERFIS -->
    <div v-if='activeTab === "profiles" && !$1t.lock.value.locked' class='rn-tab-panel'>
        <div class='rn-profiles-scroll'>
            <div style='max-width: 800px; margin: auto;'>
                <!-- Output folder -->
                <div class='text-subtitle2 text-bold text-primary'>{{ t('renamer.outputFolder') }}</div>
                <div class='column items-center q-mt-sm' style='max-width: 725px; margin: auto;'>
                    <q-toggle
                        left-label
                        class='justify-between'
                        style='width: 340px;'
                        :label='t("renamer.customOutputToggle")'
                        v-model='customOutDir'
                        @update:model-value='onToggleCustomOutDir'
                    />
                    <div v-if='!customOutDir' class='text-caption text-grey-6 q-mt-xs'>
                        {{ t('renamer.outputSameAsInput') }}
                    </div>
                    <div v-else class='full-width q-mt-sm'>
                        <ToolInputExplorer
                            v-model='config.outDir'
                            folders-only
                            :label='t("renamer.outputFolderLabel")'
                            @update:model-value='updatePreview()'
                        />
                    </div>
                </div>
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 34px;"' inset color="dark"/>

                <!-- Template -->
                <div class='text-subtitle2 text-bold text-primary custom-margin'>{{ t('renamer.templateTitle') }}</div>
                <div class='text-subtitle2 text-grey-6'>{{ t('renamer.templateHintPrefix') }} <span class='keybind-icon q-px-sm text-caption text-bold'>{{ t('renamer.click') }}</span> <span class="text-weight-bold text-caption"><q-icon style='padding-bottom: var(--space-2);' name='mdi-help-circle-outline'></q-icon> {{ t('renamer.help') }}</span> {{ t('renamer.onRight') }}</div>

                <div style='margin-top: -25px;'>
                    <div class='fake-cursor' :style='cursorStyle'>|</div>
                    <div class='template-text'>
                        <span v-if='config.template' v-html='highlighted'></span>
                        <span v-if='!config.template' class='template-input-placeholder'>{{ t('renamer.templatePlaceholder') }}</span>
                    </div>
                    <input
                        class='template-input monospace'
                        spellcheck="false"
                        ref='templateInputElem'
                        @blur='onBlur'
                        @focus='onSelectionChange'
                        @selectionchange='onSelectionChange'
                        @keyup='onSelectionChange'
                        @keydown='onKeyDown'
                        @input='(e) => templateInput(e as InputEvent)'
                        @click='onSelectionChange'
                        @paste='onPaste'
                    >
                </div>

                <!-- Autocomplete / suggestions -->
                <div v-if='suggestions.length > 0'>
                    <div class='suggestions-box' :style='suggestionsStyle'>
                        <div style='width: 40%'>
                            <div v-for='(suggestion, i) in suggestions' :key="'s'+i" class='q-mr-sm q-pa-xs' :class='{"help-suggestion-selected": i == suggestionIndex}'>
                                <q-icon name='mdi-variable' class='q-mb-xs' v-if='suggestion.kind == "variable"'></q-icon>
                                <q-icon name='mdi-information-outline' class='q-mb-xs' v-if='suggestion.kind == "property"'></q-icon>
                                <q-icon name='mdi-function' class='q-mb-xs' v-if='suggestion.kind == "function"'></q-icon>
                                <span class='q-ml-sm' :class='{"text-primary": i == suggestionIndex}'>
                                    <RenamerTokenName :token='suggestion' :params='false'></RenamerTokenName>
                                </span>
                                <span v-if='i == suggestionIndex' style='float: right;'>
                                    <q-icon name='mdi-chevron-right' class='q-mb-xs' color='primary'></q-icon>
                                </span>
                            </div>
                        </div>
                        <div style='width: 60%'>
                            <div v-if='suggestions[suggestionIndex]'>
                                <div v-if='suggestions[suggestionIndex].kind == "function"' class='q-mb-sm suggestion-help-function'>
                                    <RenamerTokenName :token='suggestions[suggestionIndex]'></RenamerTokenName>
                                    <br>
                                </div>
                                <div v-html='suggestions[suggestionIndex].doc'></div>
                            </div>
                        </div>
                    </div>
                </div>

                <!-- Saved templates -->
                <div class='row items-center justify-center q-gutter-xs q-mt-md'>
                    <span class='text-caption text-grey-6 q-mr-xs'>{{ t('renamer.savedTemplates') }}</span>
                    <q-chip
                        v-for='(tpl, i) in savedTemplates'
                        :key='"tpl" + i'
                        dense
                        clickable
                        removable
                        outline
                        color='primary'
                        class='text-caption'
                        @click='applySavedTemplate(tpl.template)'
                        @remove='removeSavedTemplate(i)'
                    >
                        {{ tpl.name }}
                        <q-tooltip class='monospace'>{{ tpl.template }}</q-tooltip>
                    </q-chip>
                    <q-btn
                        dense
                        flat
                        no-caps
                        size='sm'
                        color='primary'
                        icon='mdi-content-save-outline'
                        :label='t("renamer.saveTemplate")'
                        :disable='!config.template || !config.template.trim()'
                        @click='saveCurrentTemplate'
                    >
                        <q-tooltip>{{ t('renamer.saveTemplateTip') }}</q-tooltip>
                    </q-btn>
                </div>
            </div>

            <!-- Preview -->
            <div class='full-width' v-if='preview.length > 0'>
                <div class='q-mt-md q-mb-sm text-subtitle2 text-bold text-primary custom-margin'>{{ t('renamer.preview') }}</div>
                <div v-for='(file, i) in preview' :key='"prev"+i'>
                    <div class='text-caption monospace text-grey-5 q-my-md'>{{file[1]}}</div>
                </div>
            </div>

            <!-- Options -->
            <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 34px;"' inset color="dark"/>
            <div class='text-subtitle2 text-bold text-primary custom-margin' style='margin-bottom: var(--space-3);'>{{ t('renamer.options') }}</div>

            <div class='column flex-center'>
                <q-toggle left-label class='justify-between' style='width: 240px;' :label='t("renamer.copyFiles")' v-model='config.copy'></q-toggle>
                <q-toggle left-label class='justify-between' style='width: 240px;' :label='t("renamer.overwrite")' v-model='config.overwrite'></q-toggle>
                <q-toggle left-label class='justify-between' style='width: 240px;' :label='t("renamer.subfolders")' v-model='config.subfolders'></q-toggle>
                <q-toggle left-label class='justify-between' style='width: 240px;' :label='t("renamer.keepSubfolders")' v-model='config.keepSubfolders'></q-toggle>
            </div>

            <div class='row justify-center q-my-md q-pb-lg'>
                <q-input
                    v-model='config.separator'
                    :label='t("renamer.separator")'
                    filled
                    style='max-width: 200px;'
                ></q-input>
            </div>
        </div>

        <!-- Bottom profile bar -->
        <div class='rn-profile-bar row items-center no-wrap q-px-md'>
            <div class='col row items-center no-wrap' style='min-width: 0;'>
                <ToolProfileBar
                    :model-value='$1t.settings.value.renamerProfile'
                    :profiles='profileNames'
                    @select='loadProfile'
                    @save='saveProfile'
                    @save-as='saveProfileAs'
                    @new-profile='newProfile'
                    @remove='removeProfile'
                />
            </div>
            <div class='col-auto row items-center justify-center q-px-md'>
                <q-btn dense unelevated color='primary' icon='mdi-play-circle-outline' class='rounded-borders q-px-md text-black text-weight-medium' @click='activeTab = "run"'>
                    {{ t('at.goToRun') }}
                </q-btn>
            </div>
            <div class='col'></div>
        </div>
    </div>

    <!-- TAB: EXECUTAR -->
    <div v-if='activeTab === "run" && !$1t.lock.value.locked' class='rn-run-container'>
        <div style='max-width: 780px; margin: 0 auto;'>
            <div class='text-subtitle2 text-bold text-primary'>{{ t('at.selectInput') }}</div>
            <div class='text-subtitle2 q-mb-md text-grey-6'>{{ t('tools.inputExplorerHint') }}</div>

            <div style='max-width: 760px; margin: auto;'>
                <ToolInputExplorer v-model='config.path' @update:model-value='updatePreview()' />
            </div>

            <q-separator class='q-mx-auto q-my-lg' style='max-width: 513px;' color='dark' />

            <div style='max-width: 526px; margin: 0 auto;' class='text-left'>
                <div class='text-subtitle2 text-bold text-primary text-center q-mb-xs'>{{ t('at.profiles') }}</div>
                <div class='text-subtitle2 text-grey-6 text-center q-mb-md'>{{ t('qt.atModal.profile') }}</div>

                <div class='row items-center q-gutter-sm'>
                    <q-select
                        filled
                        dense
                        class='col'
                        v-model='$1t.settings.value.renamerProfile'
                        :options='profileNames'
                        :label='t("qt.atModal.profile")'
                        popup-content-class='no-shadow'
                        @update:model-value='loadProfile'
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
                    <div class='text-grey-4 ellipsis'>
                        <span class='text-grey-6'>Template:</span>
                        <span v-if='config.template && config.template.trim()' class='text-white monospace q-ml-xs'>{{ config.template }}</span>
                        <span v-else class='text-warning q-ml-xs'>{{ t('err.missingTemplate') }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs ellipsis' v-if='config.outDir'>
                        <span class='text-grey-6'>{{ t('renamer.outputFolderLabel') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.outDir }}</span>
                    </div>
                    <div class='text-grey-4 q-mt-xs'>
                        <span class='text-grey-6'>{{ t('renamer.copyFiles') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.copy ? 'ON' : 'OFF' }}</span>
                        <span class='text-grey-6 q-ml-md'>{{ t('renamer.overwrite') }}:</span>
                        <span class='text-white q-ml-xs'>{{ config.overwrite ? 'ON' : 'OFF' }}</span>
                    </div>
                </div>

                <div class='row justify-center q-mt-lg'>
                    <q-btn
                        unelevated
                        color='primary'
                        text-color='black'
                        icon='mdi-play'
                        class='q-px-lg text-weight-bold'
                        :label='t("common.start")'
                        :disable='!startable'
                        @click='start(false)'
                    />
                </div>
            </div>
        </div>
    </div>

    <!-- Running: progress + stop -->
    <div v-if='$1t.lock.value.locked' class='column items-center' style='margin-top: 38vh;'>
        <q-circular-progress
            :indeterminate='runTotal === 0'
            :value='runTotal ? Math.round(runDone / runTotal * 100) : 0'
            show-value
            size='72px'
            color='primary'
            track-color='grey-9'
        >{{ runTotal ? Math.round(runDone / runTotal * 100) + '%' : '' }}</q-circular-progress>
        <div class='text-caption text-grey-5 q-mt-md monospace'>
            <span v-if='runTotal'>{{ runDone }} / {{ runTotal }}</span>
            <span v-else-if='runLoaded'>{{ t('renamer.readingTags', { n: runLoaded }) }}</span>
        </div>
        <q-btn
            unelevated
            color='red'
            icon='mdi-stop'
            class='q-mt-md q-px-lg'
            :label='t("common.stop")'
            :loading='runStopping'
            @click='stopRun'
        />
    </div>

    <!-- For cursor calculations -->
    <div style='position: fixed; top: -9999px; left: -9999px; pointer-events: none;'>
        <span style='visibility: hidden; font-size: var(--fs-lg);' class='monospace' ref='textWidthRef'>abcdefghijklmnopqrstuvwxyz0123456789</span>
    </div>

</div>
</template>

<script lang='ts' setup>
import type { RenameOutcome } from '../generated/protocol';
import RenamerTokenName from '../components/RenamerTokenName.vue';
import ToolProfileBar from '../components/ToolProfileBar.vue';
import ToolInputExplorer from '../components/ToolInputExplorer.vue';
import { computed, onMounted, onUnmounted, ref, watch, watchEffect } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useServerEvent, useServerEvents } from '../scripts/events';
import type { EventOf, EventsWithPrefix } from '../scripts/protocol';
import { useI18n, translateError } from '../scripts/i18n';
import { useQuasar } from 'quasar';

class RenamerConfig {
    path?: string;
    outDir?: string;
    template = '%artist% - %title%';
    copy = false;
    subfolders = true;
    overwrite = false;
    separator = ', ';
    keepSubfolders = false;
}

const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();
const activeTab = ref<'profiles' | 'run'>('profiles');
const config = ref(new RenamerConfig());
const customOutDir = ref(false);

function onToggleCustomOutDir(enabled: boolean) {
    if (!enabled) {
        config.value.outDir = undefined;
        updatePreview();
    }
}

const profileNames = computed(() =>
    $1t.settings.value.renamerProfiles.map(p => p.name)
);

function loadProfile(name: string) {
    const p = $1t.settings.value.renamerProfiles.find(x => x.name === name);
    if (!p) return;
    const prevPath = config.value.path;
    config.value = Object.assign(new RenamerConfig(), p.config, { path: prevPath });
    customOutDir.value = Boolean(config.value.outDir && config.value.outDir.trim());
    $1t.settings.value.renamerProfile = name;
    if (templateInputElem.value) {
        templateInputElem.value.value = config.value.template || '';
    }
    updateTemplate();
    updatePreview();
    $1t.saveSettings(false);
}

function saveProfile() {
    $1t.settings.value.saveRenamerProfile($1t.settings.value.renamerProfile, config.value);
    $1t.saveSettings();
}

function saveProfileAs(name: string) {
    $1t.settings.value.saveRenamerProfile(name, config.value);
    $1t.settings.value.renamerProfile = name;
    $1t.saveSettings();
}

function newProfile(name: string) {
    $1t.settings.value.saveRenamerProfile(name, new RenamerConfig());
    loadProfile(name);
    $1t.saveSettings();
}

function removeProfile() {
    const idx = $1t.settings.value.renamerProfiles.findIndex(p => p.name === $1t.settings.value.renamerProfile);
    if (idx === -1 || $1t.settings.value.renamerProfiles.length <= 1) return;
    $1t.settings.value.renamerProfiles.splice(idx, 1);
    loadProfile($1t.settings.value.renamerProfiles[0].name);
    $1t.saveSettings();
}
const highlighted = ref<string | undefined>(undefined);
const cursor = ref(-99999);
const charWidth = ref(1.0);
const suggestions = ref<any[]>([]);
const suggestionIndex = ref(0);
const suggestionOffset = ref(0);
const suggestionsTop = ref(0);
const preview = ref<[string, string][]>([]);

const templateInputElem = ref<HTMLInputElement | undefined>();
const textWidthRef = ref<HTMLElement | undefined>();

// Handle typing into the template box
function templateInput(e: InputEvent) {
    if (!config.value.template) {
        if (!e.data) return;
        config.value.template = e.data;
    }
    
    // Autoclose
    let pos = cursor.value;
    if (e.data == '(') {
        injectTemplate(cursor.value + 1, ')');
        moveCursor(pos + 1);
    }
    if (e.data == '"') {
        injectTemplate(cursor.value, '"');
        moveCursor(pos + 1);
    }
    if (e.data == '%') {
        injectTemplate(cursor.value, '%');
        moveCursor(pos + 1);
    }

    // @ts-ignore
    config.value.template = e.target.value;
    updateTemplate();
};

function applySavedTemplate(template: string) {
    config.value.template = template;
    if (templateInputElem.value) {
        templateInputElem.value.value = template;
    }
    updateTemplate();
    updatePreview();
}

const savedTemplates = computed(() => {
    if (!$1t.settings.value.renamer.savedTemplates || $1t.settings.value.renamer.savedTemplates.length === 0) {
        return [
            { name: 'Artist - Title', template: '%artist% - %title%' },
            { name: 'DJ (Artist - Title [BPM - Key])', template: '%artist% - %title% [%bpm% - %key%]' },
        ];
    }
    return $1t.settings.value.renamer.savedTemplates;
});

function saveCurrentTemplate() {
    const tpl = (config.value.template || '').trim();
    if (!tpl) return;
    $q.dialog({
        title: t('renamer.saveTemplate'),
        message: t('renamer.saveTemplatePrompt'),
        prompt: {
            model: tpl,
            type: 'text',
        },
        cancel: true,
        persistent: false,
    }).onOk((name: string) => {
        const cleanName = (name || '').trim() || tpl;
        if (!$1t.settings.value.renamer.savedTemplates || $1t.settings.value.renamer.savedTemplates.length === 0) {
            $1t.settings.value.renamer.savedTemplates = [...savedTemplates.value];
        }
        $1t.settings.value.renamer.savedTemplates.push({ name: cleanName, template: tpl });
        $1t.saveSettings(false);
    });
}

function removeSavedTemplate(index: number) {
    if (!$1t.settings.value.renamer.savedTemplates || $1t.settings.value.renamer.savedTemplates.length === 0) {
        $1t.settings.value.renamer.savedTemplates = [...savedTemplates.value];
    }
    $1t.settings.value.renamer.savedTemplates.splice(index, 1);
    $1t.saveSettings(false);
}

// Fetch syntax highlighting and ac
function updateTemplate() {
    $1t.send('renamerSyntaxHighlight', { template: config.value.template });
    $1t.send('renamerAutocomplete', { 
        template: config.value.template.substring(0, cursor.value + 1) 
    });
    // Update cursor
    onSelectionChange();
};

// Handle paste event
function onPaste(e: ClipboardEvent) {
    setTimeout(() => {
        const value = (e as any).target.value;
        if (value) {
            config.value.template = value;
            updateTemplate();
        }
    }, 25);
}

// Handle global selection change to update fake cursor (yes, pain)
function onSelectionChange() {
    cursor.value = templateInputElem.value!.selectionStart!;
};

/// Template blur
function onBlur() {
    cursor.value = -6969;
    suggestions.value = [];
};

/// Template key down
function onKeyDown(e: KeyboardEvent) {
    // Control suggestions
    if (e.key == "ArrowDown") {
        if (suggestionIndex.value < suggestions.value.length - 1) suggestionIndex.value += 1;
        e.preventDefault();
        return;
    }
    if (e.key == "ArrowUp") {
        if (suggestionIndex.value > 0) suggestionIndex.value -= 1;
        e.preventDefault();
        return;
    }
    // Enter override
    if (e.key == "Enter") {
        if (suggestions.value[suggestionIndex.value]) {
            // Fill suggestion
            let text = suggestions.value[suggestionIndex.value].name.substring(suggestionOffset.value);
            let pos = cursor.value;
            injectTemplate(cursor.value, text);
            updateTemplate();
            moveCursor(pos + text.length);
        }
        e.preventDefault();
        return;
    }
    // Don't close again
    if (templateInputElem.value?.selectionStart == templateInputElem.value?.selectionEnd) {
        if (e.key == ')') {
            if (config.value.template[cursor.value] == ')') {
                e.preventDefault();
                moveCursor(cursor.value + 1);
            }
        }
        if (e.key == '"') {
            if (config.value.template[cursor.value] == '"') {
                e.preventDefault();
                moveCursor(cursor.value + 1);
            }
        }
        if (e.key == '%') {
            if (config.value.template[cursor.value] == '%') {
                e.preventDefault();
                moveCursor(cursor.value + 1);
            }
        }
    }
    
    return true;
}

/// Move cursor in template field
function moveCursor(pos: number) {
    templateInputElem.value?.setSelectionRange(pos, pos);
}

/// Add text to template
function injectTemplate(index: number, text: string) {
    templateInputElem.value!.value = templateInputElem.value!.value.substring(0, index) + text + templateInputElem.value!.value.substring(index);
    config.value.template = templateInputElem.value!.value;
}

/// Update the preview
// Generate preview
function updatePreview() {
    if (!config.value.path || !config.value.path.trim() || !config.value.template || !config.value.template.trim()) {
        preview.value = [];
        return;
    }
    const payload = {
        ...config.value,
        outDir: config.value.outDir?.trim() ? config.value.outDir.trim() : undefined,
    };
    $1t.send('renamerPreview', { config: payload });
}

// Start renaming
function start(force = false) {
    if (!config.value.path || !config.value.path.trim()) {
        $q.notify({
            message: t('err.selectPathFirst'),
            color: 'warning',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
        return;
    }
    if (!config.value.template || !config.value.template.trim()) {
        $q.notify({
            message: t('err.missingTemplate'),
            color: 'warning',
            textColor: 'black',
            position: 'top-right',
            timeout: 3000,
        });
        return;
    }

    // Dialog
    if (!force) {
        $q.dialog({
            title: t('renamer.warnTitle'),
            message: t('renamer.warnMsg'),
            html: true,
            ok: {
                color: 'primary',
                label: t('common.start')
            },
            cancel: {
                color: 'primary',
                flat: true,
                label: t('common.cancel')
            }
        })
        .onOk(() => {
            start(true);
        });
        return;
    }

    // Prevent reference
    const payload = JSON.parse(JSON.stringify(config.value));
    if (!payload.outDir?.trim()) payload.outDir = undefined;
    $1t.settings.value.renamer = payload;
    $1t.saveSettings(true);
    runTotal.value = 0;
    runDone.value = 0;
    runLoaded.value = 0;
    runStopping.value = false;
    $1t.lock.value.locked = true;
    $1t.send('renamerStart', { config: payload });
}

const runTotal = ref(0);
const runDone = ref(0);
const runLoaded = ref(0);
const runStopping = ref(false);

/// Files already renamed stay renamed; the rest is left untouched
function stopRun() {
    runStopping.value = true;
    $1t.send('renamerStop');
}

function escapeHtml(s: string) {
    return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

/// Move suggestions box
function onScroll(e: Event) {
    // @ts-ignore
    suggestionsTop.value = e.target.scrollTop;
}

onMounted(() => {
    const onRenamerEvent = (json: EventsWithPrefix<'renamer'>) => {
        switch (json.action) {
            // Syntax highlight
            case 'renamerSyntaxHighlight':
                highlighted.value = json.html;
                break;
            case 'renamerLoading':
                runLoaded.value = json.loaded ?? 0;
                break;
            case 'renamerStart':
                runTotal.value = json.files ?? 0;
                break;
            case 'renamerProgress':
                runDone.value = json.done ?? runDone.value;
                if (json.total) runTotal.value = json.total;
                break;
            // Finished
            case 'renamerDone': {
                $1t.lock.value.locked = false;
                runStopping.value = false;
                const results: RenameOutcome[] = json.results ?? [];
                const count = (s: string) => results.filter(r => r.state === s).length;
                const failedList = results.filter(r => r.state === 'failed').slice(0, 20)
                    .map(r => `<div class="text-caption"><b>${escapeHtml(r.from.split(/[\\/]/).pop() ?? '')}</b>: ${escapeHtml(r.error ? translateError(r.error) : '')}</div>`).join('');
                const summary = t('renamer.summary', { done: count('done'), skipped: count('skipped'), failed: count('failed') });
                $q.dialog({
                    title: json.error ? t('common.error') : (json.stopped ? `${t('common.done')} ${t('qt.tool.stopped')}` : t('common.done')),
                    message: json.error
                        ? escapeHtml(translateError(json.error))
                        : `${t('renamer.doneMsg')}<br><span class="text-grey-5">${summary}</span>${failedList ? `<div class="q-mt-sm">${failedList}</div>` : ''}`,
                    html: true,
                    ok: {
                        color: 'primary',
                        label: t('common.openFolder')
                    },
                    cancel: {
                        color: 'primary',
                        flat: true,
                        label: t('common.close')
                    }
                }).onOk(() => {
                    $1t.send('openFolder', { path: config.value.outDir ?? config.value.path ?? '' });
                });
                break;
            }
            // Suggestions
            case 'renamerAutocomplete':
                suggestions.value = json.suggestions;
                suggestionOffset.value = json.offset;
                if (suggestionIndex.value > suggestions.value.length)
                    suggestionIndex.value = 0;
                break;
            // Preview renamed files
            case 'renamerPreview':
                preview.value = json.files;
                break;
            default:
                console.error(`Unknown action: ${json}`);
        }
    };
    useServerEvents('renamer', onRenamerEvent);

    // Restore settings
    if ($1t.settings.value.renamer) {
        config.value = Object.assign({}, config.value, $1t.settings.value.renamer);
        customOutDir.value = Boolean(config.value.outDir && config.value.outDir.trim());
        // console.log(config.value);
        if (config.value.template) {
            $1t.send('renamerSyntaxHighlight', { template: config.value.template });
            // @ts-ignore
            document.getElementsByClassName('template-input')[0].value = config.value.template;
        }
    }

    // Fix scroll suggestions box
    document.addEventListener('scroll', onScroll, true);
});

// Calculate character width after render
watchEffect(() => {
    setTimeout(() => {
        charWidth.value = textWidthRef.value!.offsetWidth / 36.0;
    }, 100);
})

onUnmounted(() => {
    // Remove event
    document.removeEventListener('scroll', onScroll, true);
});

const startable = computed(() => Boolean(config.value.path?.trim() && config.value.template?.trim()));
const cursorStyle = computed(() => `margin-left: ${12 + cursor.value * charWidth.value}px`);
const suggestionsStyle = computed(() => {
    let top = `margin-top: -${suggestionsTop}px;`;
        if ((cursor.value * charWidth.value) > 500) {
            return `${top} margin-left: ${12 + cursor.value * charWidth.value - 500}px`;
        }
    return `${top} margin-left: ${12 + cursor.value * charWidth.value}px`;
});

watch(() => config.value.template, () => {
    // Debounce and render preview
    let cur = config.value.template;
    setTimeout(() => {
        if (cur != config.value.template || !config.value.template || !startable.value) return;
        updatePreview();
    }, 400);
});
</script>

<style lang='scss'>
.rn-root {
    height: calc(100vh - 96px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.rn-subtabs {
    flex-shrink: 0;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.rn-tab-panel {
    flex: 1 1 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
}
.rn-profiles-scroll {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 16px 32px;
}
.rn-run-container {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    padding: 28px 24px 48px;
}
.rn-profile-bar {
    flex-shrink: 0;
    width: 100%;
    height: 64px;
    background-color: var(--q-accent);
}
.template-input {
    text-align: left;
    background-color: #99999910;
    padding-left: 12px;
    padding-right: 12px;
    padding-top: 20px;
    padding-bottom: 20px;
    outline: none !important;
    border-radius: var(--radius-sm);
    font-size: var(--fs-lg);
    width: 800px;
    border: none;
    color: #ffffff00;
}

.template-input-placeholder {
    color: #ffffffb2;
    border-style: none;
}

.template-text span {
    font-family: var(--font-mono) !important;
}

.template-text {
    position: relative; 
    z-index: 10; 
    top: 44px;
    margin-left: 12px;
    font-size: var(--fs-lg);
    max-width: 776px;
    text-align: left;
    pointer-events: none;
}

.fake-cursor {
    position: relative;
    top: 57px;
    z-index: 20;
    height: 16px;
    width: 4px;
    margin-left: 12px;
    font-weight: bold;
    font-size: 20px;
    transition: margin-left 0.1s;
    animation-name: blink;
    animation-duration: 2s;
    animation-iteration-count: infinite;
}

@keyframes blink {
    0% { opacity: 0.25; }
    50% { opacity: 0.64; }
    100% { opacity: 0.25; }
}

.suggestions-box {
    background-color: #111111;
    max-width: 500px;
    width: 500px;
    font-size: var(--fs-lg);
    text-align: left;
    padding: 8px;
    display: flex;
    position: absolute;
    z-index: 10;
}

.suggestion-help-function {
    font-size: var(--fs-md);
}

.help-suggestion-selected {
    background-color: #070707;
}

.custom-margin {
    margin-top: 35px !important;
}

.keybind-icon {
    padding: 4px;
    border-radius: var(--radius-sm);
    background: #262828;
    margin-bottom: 4px;
    margin-left: 4px;
}
</style>