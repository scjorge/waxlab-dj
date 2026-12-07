<!-- The command palette (⌘K / Ctrl+K, ADR 004): a search box over a list of commands (screens,
     playlists, actions). Arrows move, Enter runs, Escape closes.
     <WlCommandPalette v-model='open' :commands='commands' @run='run' />
     Props: v-model (open), commands, placeholder, empty (the text when nothing matches).
     Emits run(command). -->
<template>
<q-dialog v-model='open' position='top' class='wl-palette-dialog' @show='focus' @hide='query = ""'>
    <div class='wl-palette' data-test='command-palette' @keydown='onKey'>
        <div class='wl-palette__search'>
            <WlIcon name='mdi-magnify' size='md' tone='faint' />
            <input
                ref='input'
                v-model='query'
                class='wl-palette__input'
                :placeholder='placeholder'
                :aria-label='placeholder'
                aria-controls='wl-palette-list'
                :aria-activedescendant='results[cursor] ? `wl-palette-${results[cursor].id}` : undefined'
                data-test='command-palette-input'
                role='combobox'
                aria-expanded='true'
            />
            <span class='wl-palette__kbd'>esc</span>
        </div>
        <ul id='wl-palette-list' class='wl-palette__list' role='listbox'>
            <li
                v-for='(c, i) in results'
                :id='`wl-palette-${c.id}`'
                :key='c.id'
                class='wl-palette__item'
                :class='{ "wl-palette__item--on": i === cursor }'
                role='option'
                :aria-selected='i === cursor'
                :data-test='`command-${c.id}`'
                @mousemove='cursor = i'
                @click='run(c)'
            >
                <WlIcon :name='c.icon' size='md' />
                <span class='wl-palette__label ellipsis'>{{ c.label }}</span>
                <span class='wl-palette__kind'>{{ c.kind }}</span>
            </li>
            <li v-if='!results.length' class='wl-palette__empty'>{{ empty }}</li>
        </ul>
    </div>
</q-dialog>
</template>

<script lang='ts' setup>
import { computed, ref, watch } from 'vue';
import { searchCommands, type Command } from '../../logic/shellNav';
import WlIcon from './WlIcon.vue';

const props = defineProps<{ commands: Command[]; placeholder: string; empty: string }>();
const emit = defineEmits<{ run: [command: Command] }>();
const open = defineModel<boolean>({ default: false });

const query = ref('');
const cursor = ref(0);
const input = ref<HTMLInputElement>();
const results = computed(() => searchCommands(props.commands, query.value));
watch(query, () => { cursor.value = 0; });

function focus() {
    input.value?.focus();
}

function run(c: Command) {
    open.value = false;
    emit('run', c);
}

function onKey(e: KeyboardEvent) {
    const n = results.value.length;
    if (e.key === 'ArrowDown' && n) { cursor.value = (cursor.value + 1) % n; e.preventDefault(); }
    else if (e.key === 'ArrowUp' && n) { cursor.value = (cursor.value - 1 + n) % n; e.preventDefault(); }
    else if (e.key === 'Enter' && results.value[cursor.value]) { run(results.value[cursor.value]); e.preventDefault(); }
}
</script>

<style scoped>
.wl-palette {
    width: min(var(--dialog-lg), 92vw); margin-top: 12vh; overflow: hidden;
    background: var(--bg-2); border: 1px solid var(--line-strong); border-radius: var(--radius-lg); box-shadow: var(--shadow-2);
}
.wl-palette__search { display: flex; align-items: center; gap: var(--space-4); padding: var(--space-4) var(--space-5); border-bottom: 1px solid var(--line); }
.wl-palette__input {
    flex: 1 1 auto; min-width: 0; border: 0; outline: 0; background: transparent;
    color: var(--text-1); font-size: var(--fs-lg); user-select: text;
}
.wl-palette__input::placeholder { color: var(--text-3); }
.wl-palette__kbd { padding: 0 var(--space-2); border: 1px solid var(--line-strong); border-radius: var(--space-2); font-size: var(--fs-2xs); color: var(--text-3); }
.wl-palette__list { max-height: min(60vh, calc(10 * var(--control-h))); margin: 0; padding: var(--space-2); overflow-y: auto; list-style: none; }
.wl-palette__item {
    display: flex; align-items: center; gap: var(--space-4); height: calc(var(--control-h) + var(--space-2));
    padding: 0 var(--space-4); border-radius: var(--radius-sm); color: var(--text-2); cursor: pointer;
}
.wl-palette__item--on { background: var(--bg-active); color: var(--text-1); }
.wl-palette__label { flex: 1 1 auto; min-width: 0; font-size: var(--fs-base); }
.wl-palette__kind { flex-shrink: 0; font-size: var(--fs-xs); color: var(--text-3); }
.wl-palette__empty { padding: var(--space-5); font-size: var(--fs-sm); color: var(--text-3); text-align: center; }
</style>
