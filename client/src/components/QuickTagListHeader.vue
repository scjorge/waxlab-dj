<template>
<!-- Column header, mirrors the column layout of QuickTagTile / QuickTagTileThin -->
<div class='qt-list-header wl-bg-1 text-caption text-weight-medium wl-text-2 text-uppercase'>

    <!-- Thin tracks, columns resizable by dragging the right edge (double click = reset), right click = choose columns -->
    <div v-if='thin' class='row items-center no-wrap qt-list-header-thin'>
        <div class='qt-thin-col qt-header-cell text-center qtt-col-num'>#</div>
        <div class='qt-thin-col qt-header-cell text-center qtt-col-status' :title='fieldLabel("status")'>
            <q-icon name='mdi-sine-wave' size='14px' color='wl-2' />
        </div>
        <template v-for='column in thinColumns' :key='column.id'>
            <div
                v-if='column.id != "custom"'
                :data-col-id='column.id'
                class='qt-thin-col qt-header-cell text-no-wrap ellipsis'
                :class='[column.class, { "qt-col-drag-over": dragOverId == column.id, "qt-col-dragging": draggingId == column.id }]'
                :style='column.style'
                @mousedown='(e: MouseEvent) => startReorder(e, column.id)'
            >
                <span v-if='column.id != "art"' :class='cls(column.id)' @click='onSortClick(column.id)'>{{column.label}}<q-icon v-if='icon(column.id)' :name='icon(column.id)'></q-icon></span>
                <span v-else>{{column.label}}</span>
                <div class='qt-col-resizer' @mousedown.stop.prevent='(e: MouseEvent) => startResize(e, column.id)' @dblclick.stop='resetWidth(column.id)'></div>
            </div>
            <div
                v-else
                data-col-id='custom'
                class='q-px-sm text-no-wrap qt-header-cell'
                :class='[qt.columnWidths.custom ? "qt-thin-col" : "col qt-thin-custom", { "qt-col-drag-over": dragOverId == "custom", "qt-col-dragging": draggingId == "custom" }]'
                :style='qt.columnWidths.custom ? `width: var(${columnVar("custom")}, 120px)` : ""'
                @mousedown='(e: MouseEvent) => startReorder(e, "custom")'
            >
                <span :class='cls("custom")' @click='onSortClick("custom")'>{{ fieldLabel('custom') }}<q-icon v-if='icon("custom")' :name='icon("custom")'></q-icon></span>
                <div class='qt-col-resizer' @mousedown.stop.prevent='(e: MouseEvent) => startResize(e, "custom")' @dblclick.stop='resetWidth("custom")'></div>
            </div>
        </template>

        <!-- Column chooser -->
        <q-menu touch-position context-menu class='qt-columns-menu'>
            <q-list class='wl-menu-lg' dense>
                <q-item-label header class='text-primary text-bold text-uppercase'>{{ t('qt.cols.title') }}</q-item-label>
                <q-item v-for='column in BUILTIN_COLUMNS' :key='column.id' tag='label' dense :disable='column.id == "title"'>
                    <q-item-section side><q-checkbox dense :model-value='!qt.hiddenColumns.includes(column.id)' @update:model-value='toggleBuiltin(column.id)' :disable='column.id == "title"'></q-checkbox></q-item-section>
                    <q-item-section>{{ fieldLabel(column.id == 'art' ? 'albumArt' : column.id, column.label) }}</q-item-section>
                </q-item>
                <q-separator class='q-my-xs'></q-separator>
                <q-item-label header class='text-primary text-bold text-uppercase'>{{ t('qt.cols.tags') }}</q-item-label>
                <q-item v-for='column in tagColumns' :key='column.id' tag='label' dense>
                    <q-item-section side><q-checkbox dense :model-value='qt.extraColumns.includes(column.id)' @update:model-value='toggleExtra(column.id)'></q-checkbox></q-item-section>
                    <q-item-section>{{ fieldLabel(column.id, column.label) }}</q-item-section>
                </q-item>
                <q-item dense>
                    <q-item-section>
                        <q-input dense filled v-model='customTag' :label='t("qt.cols.otherTag")' @keyup.enter='addCustomTag' @click.stop>
                            <template v-slot:append>
                                <q-btn dense flat round icon='mdi-plus' color='primary' @click.stop='addCustomTag' :disable='!customTag.trim()'></q-btn>
                            </template>
                        </q-input>
                    </q-item-section>
                </q-item>
                <q-separator class='q-my-xs'></q-separator>
                <q-item clickable v-close-popup @click='resetColumns'>
                    <q-item-section side><q-icon name='mdi-restore' size='xs'></q-icon></q-item-section>
                    <q-item-section>{{ t('qt.cols.reset') }}</q-item-section>
                </q-item>
            </q-list>
        </q-menu>
    </div>

    <!-- Normal tracks (labels stacked the same way as values in the tile) -->
    <div v-else class='q-mx-md'>
        <div class='row no-wrap items-end q-pl-md'>
            <!-- Art -->
            <div class='col-1'></div>
            <div class='col-4 q-pl-sm text-no-wrap column'>
                <span><span :class='cls("title")' @click='emit("sort", "title")'>{{ fieldLabel('title') }}<q-icon v-if='icon("title")' :name='icon("title")'></q-icon></span></span>
                <span><span :class='cls("artist")' @click='emit("sort", "artist")'>{{ fieldLabel('artist') }}<q-icon v-if='icon("artist")' :name='icon("artist")'></q-icon></span></span>
            </div>
            <div class='col-7 row no-wrap items-end text-center'>
                <div class='col-3'><span :class='cls("mood")' @click='emit("sort", "mood")'>{{ fieldLabel('mood') }}<q-icon v-if='icon("mood")' :name='icon("mood")'></q-icon></span></div>
                <div class='col-3'><span :class='cls("energy")' @click='emit("sort", "energy")'>{{ fieldLabel('energy') }}<q-icon v-if='icon("energy")' :name='icon("energy")'></q-icon></span></div>
                <div class='col-4 text-no-wrap column'>
                    <span><span :class='cls("genre")' @click='emit("sort", "genre")'>{{ fieldLabel('genre') }}<q-icon v-if='icon("genre")' :name='icon("genre")'></q-icon></span></span>
                    <span><span :class='cls("year")' @click='emit("sort", "year")'>{{ fieldLabel('year') }}<q-icon v-if='icon("year")' :name='icon("year")'></q-icon></span></span>
                </div>
                <div class='col-1 text-no-wrap column'>
                    <span><span :class='cls("bpm")' @click='emit("sort", "bpm")'>BPM<q-icon v-if='icon("bpm")' :name='icon("bpm")'></q-icon></span></span>
                    <span><span :class='cls("key")' @click='emit("sort", "key")'>{{ fieldLabel('key') }}<q-icon v-if='icon("key")' :name='icon("key")'></q-icon></span></span>
                </div>
                <div class='col-1 text-no-wrap'><span :class='cls("custom")' @click='emit("sort", "custom")'>{{ fieldLabel('custom') }}<q-icon v-if='icon("custom")' :name='icon("custom")'></q-icon></span></div>
            </div>
        </div>
    </div>

</div>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n, fieldLabel } from '../scripts/i18n';
import { BUILTIN_COLUMNS, TAG_COLUMNS, CUSTOM_TAG_PREFIX, getTagColumn, columnVar, orderedThinColumnIds } from '../scripts/qtcolumns';

/// Padding classes of built-in columns, must match QuickTagTileThin
const COLUMN_CLASS: Record<string, string> = {
    title: 'q-px-sm', artist: 'q-px-sm', mood: 'q-px-sm', energy: 'q-px-sm', year: 'q-pl-sm'
};
const MIN_WIDTH = 32;

const $1t = get1t();
const props = defineProps({
    thin: { default: false, type: Boolean },
    sortOption: { required: true, type: String },
    sortDescending: { default: false, type: Boolean },
    showOrderCol: { default: false, type: Boolean }
});
const emit = defineEmits<{ sort: [option: string], resized: [] }>();

const qt = computed(() => $1t.settings.value.quickTag);
const customTag = ref('');
const draggingId = ref<string | undefined>();
const dragOverId = ref<string | undefined>();
let suppressClick = false;
const { t } = useI18n();

/// Visible columns in display order
const thinColumns = computed(() => {
    const builtinMap = new Map(BUILTIN_COLUMNS.map(c => [c.id, c]));
    return orderedThinColumnIds(qt.value).map(id => {
        const b = builtinMap.get(id);
        if (b) {
            return { id: b.id, label: fieldLabel(b.id, b.label), class: `qt-thin-${b.id} ${COLUMN_CLASS[b.id] ?? ''}`, style: '' };
        }
        const extra = getTagColumn(id);
        return { id, label: fieldLabel(id, extra?.label ?? id), class: 'q-px-sm', style: `width: var(${columnVar(id)}, 120px)` };
    });
});

/// Predefined + user added tag columns
const tagColumns = computed(() => [
    ...TAG_COLUMNS,
    ...qt.value.extraColumns.filter(id => id.startsWith(CUSTOM_TAG_PREFIX)).map(id => getTagColumn(id)!)
]);

function toggleBuiltin(id: string) {
    const hidden = qt.value.hiddenColumns;
    const i = hidden.indexOf(id);
    if (i == -1) hidden.push(id); else hidden.splice(i, 1);
    columnsChanged();
}

function toggleExtra(id: string) {
    const extra = qt.value.extraColumns;
    const i = extra.indexOf(id);
    if (i == -1) extra.push(id); else extra.splice(i, 1);
    columnsChanged();
}

/// Add column for any tag by name
function addCustomTag() {
    const name = customTag.value.trim();
    if (!name) return;
    const id = `${CUSTOM_TAG_PREFIX}${name}`;
    if (!qt.value.extraColumns.includes(id)) qt.value.extraColumns.push(id);
    customTag.value = '';
    columnsChanged();
}

function resetColumns() {
    qt.value.hiddenColumns = [];
    qt.value.extraColumns = [];
    qt.value.columnWidths = {};
    qt.value.columnOrder = [];
    columnsChanged();
}

function onSortClick(id: string) {
    if (suppressClick) {
        suppressClick = false;
        return;
    }
    emit('sort', id);
}

function startReorder(e: MouseEvent, sourceId: string) {
    if (e.button !== 0) return;
    const headerRow = (e.currentTarget as HTMLElement).parentElement;
    if (!headerRow) return;

    const startX = e.clientX;
    let active = false;

    const findTarget = (clientX: number): string | undefined => {
        const cells = Array.from(headerRow.querySelectorAll<HTMLElement>('[data-col-id]'));
        for (const cell of cells) {
            const rect = cell.getBoundingClientRect();
            if (clientX >= rect.left && clientX <= rect.right) {
                return cell.dataset.colId;
            }
        }
        return undefined;
    };

    const move = (ev: MouseEvent) => {
        if (!active && Math.abs(ev.clientX - startX) > 6) {
            active = true;
            draggingId.value = sourceId;
            document.body.classList.add('qt-reordering');
        }
        if (!active) return;
        const hit = findTarget(ev.clientX);
        dragOverId.value = hit && hit !== sourceId ? hit : undefined;
    };

    const up = () => {
        window.removeEventListener('mousemove', move);
        window.removeEventListener('mouseup', up);
        document.body.classList.remove('qt-reordering');

        if (active) {
            suppressClick = true;
            setTimeout(() => { suppressClick = false; }, 50);
            const targetId = dragOverId.value;
            if (targetId && targetId !== sourceId) {
                const current = orderedThinColumnIds({ ...qt.value, hiddenColumns: [] });
                const from = current.indexOf(sourceId);
                const to = current.indexOf(targetId);
                if (from !== -1 && to !== -1) {
                    current.splice(from, 1);
                    current.splice(to, 0, sourceId);
                    qt.value.columnOrder = current;
                    columnsChanged();
                }
            }
        }
        draggingId.value = undefined;
        dragOverId.value = undefined;
    };

    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', up);
}

function columnsChanged() {
    $1t.saveSettings(false);
    emit('resized');
}

/// Drag column edge to resize
function startResize(e: MouseEvent, id: string) {
    const cell = (e.target as HTMLElement).parentElement!;
    const startX = e.clientX;
    const startWidth = cell.getBoundingClientRect().width;
    const widths = $1t.settings.value.quickTag.columnWidths;
    const move = (ev: MouseEvent) => {
        widths[id] = Math.max(MIN_WIDTH, Math.round(startWidth + ev.clientX - startX));
    };
    const up = () => {
        window.removeEventListener('mousemove', move);
        window.removeEventListener('mouseup', up);
        document.body.classList.remove('qt-resizing');
        $1t.saveSettings(false);
        emit('resized');
    };
    document.body.classList.add('qt-resizing');
    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', up);
}

/// Reset column to default width
function resetWidth(id: string) {
    delete $1t.settings.value.quickTag.columnWidths[id];
    $1t.saveSettings(false);
    emit('resized');
}

/// Classes for sort label
function cls(option: string) {
    return { 'qt-sort-label': true, 'wl-text-1': props.sortOption == option };
}

/// Sort direction icon for the active column
function icon(option: string) {
    if (props.sortOption != option) return undefined;
    return props.sortDescending ? 'mdi-arrow-down' : 'mdi-arrow-up';
}
</script>

<style lang='scss'>
.qt-list-header {
    padding-top: 4px;
    padding-bottom: 4px;
    letter-spacing: 0.5px;
}

.qt-list-header-thin {
    margin-left: 4px;
    margin-right: 4px;
}

.qt-sort-label {
    cursor: pointer;
}

.qt-header-cell {
    position: relative;
    cursor: grab;
}

.qt-col-drag-over {
    box-shadow: inset 2px 0 0 var(--q-primary);
    background: color-mix(in srgb, var(--accent) 9%, transparent);
}

.qt-col-dragging {
    opacity: 0.55;
}

.qt-reordering, .qt-reordering * {
    cursor: grabbing !important;
    user-select: none !important;
}

.qt-col-resizer {
    position: absolute;
    top: -4px;
    right: 0;
    bottom: -4px;
    width: 7px;
    cursor: col-resize;
    border-right: 1px solid var(--line-strong);
}

.qt-col-resizer:hover, .qt-resizing .qt-col-resizer:active {
    border-right: 2px solid var(--q-primary);
}

.qt-resizing, .qt-resizing * {
    cursor: col-resize !important;
    user-select: none !important;
}

.qt-sort-label:hover {
    color: var(--text-1);
}

.qt-sort-label .q-icon {
    margin-bottom: 2px;
    margin-left: 2px;
}

.qt-list-header-thin {
    min-width: max-content;
}
</style>

<style scoped>
/* Fixed columns of the thin list: position and status (the header uses the same widths) */
.qtt-col-num { width: 44px; flex-shrink: 0; }
.qtt-col-status { width: 28px; flex-shrink: 0; }
</style>
