<template>
<div>
    <div style='margin-top: calc(-1 * var(--space-6));'>
        <div class='fake-cursor' :style='cursorStyle'>|</div>
        <div class='template-text'>
            <span v-if='modelValue' v-html='highlighted'></span>
            <span v-if='!modelValue' class='template-input-placeholder'>{{ t('renamer.templatePlaceholder') }}</span>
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

    <!-- For cursor calculations -->
    <div style='position: fixed; top: -9999px; left: -9999px; pointer-events: none;'>
        <span style='visibility: hidden; font-size: var(--fs-lg);' class='monospace' ref='textWidthRef'>abcdefghijklmnopqrstuvwxyz0123456789</span>
    </div>
</div>
</template>

<script lang='ts' setup>
// The renamer's template box: syntax highlight, a fake cursor and autocomplete from the backend
// (6.3, from Renamer.vue). The highlight and suggestions come as `renamer…` events.
import { computed, onMounted, onUnmounted, ref, watch, watchEffect } from 'vue';
import RenamerTokenName from '../RenamerTokenName.vue';
import { get1t } from '../../scripts/onetagger';
import { useServerEvent } from '../../scripts/events';
import { useI18n } from '../../scripts/i18n';

const props = defineProps<{ modelValue: string }>();
const emit = defineEmits<{ (e: 'update:modelValue', v: string): void }>();

const $1t = get1t();
const { t } = useI18n();

const highlighted = ref<string | undefined>(undefined);
const cursor = ref(-99999);
const charWidth = ref(1.0);
const suggestions = ref<any[]>([]);
const suggestionIndex = ref(0);
const suggestionOffset = ref(0);
const suggestionsTop = ref(0);
const templateInputElem = ref<HTMLInputElement | undefined>();
const textWidthRef = ref<HTMLElement | undefined>();

// The latest value, also between an edit and the parent's update coming back
let template = props.modelValue ?? '';
watch(() => props.modelValue, (v) => { template = v ?? ''; });
function setValue(v: string) {
    template = v;
    emit('update:modelValue', v);
}

// Handle typing into the template box
function templateInput(e: InputEvent) {
    if (!template) {
        if (!e.data) return;
        setValue(e.data);
    }

    // Autoclose
    const pos = cursor.value;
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

    setValue((e.target as HTMLInputElement).value);
    updateTemplate();
}

// Fetch syntax highlighting and ac
function updateTemplate() {
    $1t.send('renamerSyntaxHighlight', { template });
    $1t.send('renamerAutocomplete', {
        template: template.substring(0, cursor.value + 1)
    });
    // Update cursor
    onSelectionChange();
}

// Handle paste event
function onPaste(e: ClipboardEvent) {
    setTimeout(() => {
        const value = (e.target as HTMLInputElement).value;
        if (value) {
            setValue(value);
            updateTemplate();
        }
    }, 25);
}

// Handle global selection change to update fake cursor (yes, pain)
function onSelectionChange() {
    cursor.value = templateInputElem.value!.selectionStart!;
}

/// Template blur
function onBlur() {
    cursor.value = -6969;
    suggestions.value = [];
}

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
            const text = suggestions.value[suggestionIndex.value].name.substring(suggestionOffset.value);
            const pos = cursor.value;
            injectTemplate(cursor.value, text);
            updateTemplate();
            moveCursor(pos + text.length);
        }
        e.preventDefault();
        return;
    }
    // Don't close again
    if (templateInputElem.value?.selectionStart == templateInputElem.value?.selectionEnd) {
        for (const closing of [')', '"', '%']) {
            if (e.key == closing && template[cursor.value] == closing) {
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
    const el = templateInputElem.value!;
    el.value = el.value.substring(0, index) + text + el.value.substring(index);
    setValue(el.value);
}

/// Put a template in the box (a saved one, or the profile's)
function setTemplate(value: string, autocomplete = true) {
    if (templateInputElem.value) {
        templateInputElem.value.value = value;
    }
    setValue(value);
    if (autocomplete) {
        updateTemplate();
    } else {
        $1t.send('renamerSyntaxHighlight', { template: value });
    }
}

/// Move suggestions box
function onScroll(e: Event) {
    suggestionsTop.value = (e.target as HTMLElement).scrollTop;
}

useServerEvent('renamerSyntaxHighlight', (json) => {
    highlighted.value = json.html;
});
useServerEvent('renamerAutocomplete', (json) => {
    suggestions.value = json.suggestions;
    suggestionOffset.value = json.offset;
    if (suggestionIndex.value > suggestions.value.length)
        suggestionIndex.value = 0;
});

onMounted(() => {
    // Fix scroll suggestions box
    document.addEventListener('scroll', onScroll, true);
});
onUnmounted(() => {
    document.removeEventListener('scroll', onScroll, true);
});

// Calculate character width after render
watchEffect(() => {
    setTimeout(() => {
        if (textWidthRef.value) charWidth.value = textWidthRef.value.offsetWidth / 36.0;
    }, 100);
});

const cursorStyle = computed(() => `margin-left: ${12 + cursor.value * charWidth.value}px`);
const suggestionsStyle = computed(() => {
    const top = `margin-top: -${suggestionsTop.value}px;`;
    if ((cursor.value * charWidth.value) > 500) {
        return `${top} margin-left: ${12 + cursor.value * charWidth.value - 500}px`;
    }
    return `${top} margin-left: ${12 + cursor.value * charWidth.value}px`;
});

defineExpose({ setTemplate });
</script>
