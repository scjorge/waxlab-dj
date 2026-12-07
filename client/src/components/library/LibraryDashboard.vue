<template>
<div>
    <div v-if="state.dashboardLoading && !state.dashboard" class="row items-center wl-gap-sm q-pa-md text-caption wl-text-2">
        <q-spinner-dots color="primary" size="20px" />
        <span>{{ t('library.dash.computing') }}</span>
    </div>
    <div v-else-if="!state.dashboard || state.dashboard.totalTracks === 0" class="column flex-center wl-text-2 q-pa-xl">
        <q-icon name="mdi-music-off" size="52px" class="q-mb-sm wl-text-3" />
        <div class="text-body1 text-center q-mb-sm">{{ t('library.emptyTracks') }}</div>
        <q-btn
            outline color="primary" no-caps icon="mdi-sync"
            :label="t('library.scan')"
            @click="syncLibrarySettingsAndScan(true)"
        />
    </div>
    <div v-else class="lib-dashboard">
        <!-- Row 1: Acervo & Analisadas on the same line -->
        <div class="lib-dash-grid-2 lib-dash-wide">
            <div class="lib-dash-card">
                <div class="lib-dash-label">{{ t('library.dash.collection') }}</div>
                <div class="lib-dash-value monospace ellipsis">{{ state.dashboard.totalTracks }} <span class="lib-dash-unit">{{ t('common.tracks') }}</span></div>
                <div class="lib-dash-sub monospace ellipsis">
                    {{ fmtHours(state.dashboard.totalDurationSec) }} · {{ fmtBytes(state.dashboard.totalSizeBytes) }}
                </div>
            </div>

            <div class="lib-dash-card column justify-center">
                <div class="row items-center justify-between no-wrap">
                    <span class="lib-dash-label">{{ t('library.dash.analyzed') }}</span>
                    <span class="text-caption text-primary text-bold monospace">{{ fmtPct(dashAnalyzedPct) }}</span>
                </div>
                <div class="lib-dash-value monospace ellipsis">
                    {{ state.dashboard.analyzedCount }} <span class="lib-dash-unit">/ {{ state.dashboard.totalTracks }}</span>
                </div>
                <div class="lib-dash-track q-mt-xs">
                    <div class="lib-dash-fill-teal" :style="{ width: Math.min(100, dashAnalyzedPct) + '%' }"></div>
                </div>
            </div>
        </div>

        <!-- Row 2: Pendências -->
        <div class="lib-dash-card lib-dash-wide">
            <div class="lib-dash-label q-mb-xs">{{ t('library.dash.pending') }}</div>
            <div class="row wrap" style="gap: var(--space-3);">
                <button
                    v-for="p in pendingPills"
                    :key="p.filter"
                    type="button"
                    class="lib-dash-pill"
                    :class="p.cls"
                    @click="openPendingInTag(p.filter)"
                >
                    {{ t(p.label) }} <b>{{ p.count }}</b>
                    <q-icon name="mdi-arrow-right" size="12px" class="lib-dash-pill-go" />
                    <q-tooltip>{{ t('library.dash.openFiltered') }}</q-tooltip>
                </button>
                <span v-if="state.dashboard.missingCount > 0" class="lib-dash-pill lib-dash-pill-danger lib-dash-pill-static">
                    {{ t('library.dash.missing') }} <b>{{ state.dashboard.missingCount }}</b>
                    <q-tooltip>{{ t('library.dash.missingTip') }}</q-tooltip>
                </span>
                <span
                    v-if="pendingPills.length === 0 && !state.dashboard.missingCount"
                    class="text-caption text-teal-4"
                >
                    {{ t('library.dash.allFilled') }}
                </span>
            </div>
        </div>

        <!-- Row 3: Qualidade / Formatos (barras separadas) -->
        <div class="lib-dash-card">
            <div class="row items-center justify-between no-wrap q-mb-sm">
                <span class="lib-dash-label">{{ t('library.dash.formats') }}</span>
                <span class="text-caption text-blue-3 text-bold monospace">{{ fmtPct(dashLosslessPct) }} Lossless</span>
            </div>
            <div v-if="state.dashboard.formats.length === 0" class="text-caption wl-text-2">{{ t('library.dash.noFormats') }}</div>
            <div v-else class="column" style="gap: var(--space-3);">
                <div v-for="f in state.dashboard.formats" :key="f.label" class="row items-center no-wrap wl-gap-x-sm lib-dash-bar-row">
                    <span class="text-caption wl-text-1 monospace ellipsis lib-dash-row-name">{{ f.label }}</span>
                    <div class="col lib-dash-track">
                        <div class="lib-dash-fill-blue" :style="{ width: Math.min(100, f.percent) + '%' }"></div>
                    </div>
                    <span class="text-caption wl-text-1 monospace lib-dash-row-val">{{ fmtPct(f.percent) }} · {{ f.count }}</span>
                </div>
            </div>
        </div>

        <!-- Row 4: Top Gêneros -->
        <div class="lib-dash-card">
            <div class="lib-dash-label q-mb-sm">{{ t('library.dash.topGenres') }}</div>
            <div v-if="state.dashboard.genres.length === 0" class="text-caption wl-text-2">{{ t('library.dash.noGenres') }}</div>
            <div v-else class="column" style="gap: var(--space-3);">
                <div v-for="g in state.dashboard.genres" :key="g.label" class="row items-center no-wrap wl-gap-x-sm lib-dash-bar-row">
                    <span class="text-caption wl-text-1 ellipsis lib-dash-row-name">{{ g.label }}</span>
                    <div class="col lib-dash-track">
                        <div class="lib-dash-fill-teal" :style="{ width: Math.min(100, g.percent) + '%' }"></div>
                    </div>
                    <span class="text-caption wl-text-1 monospace lib-dash-row-val">{{ fmtPct(g.percent) }} · {{ g.count }}</span>
                </div>
            </div>
        </div>

        <!-- Row 5: BPM & Tonalidades -->
        <div class="lib-dash-card">
            <div class="lib-dash-label q-mb-sm">{{ t('library.dash.bpmKeys') }}</div>
            <div class="column q-mb-sm" style="gap: var(--space-3);">
                <div v-for="b in state.dashboard.bpmBuckets" :key="b.label" class="row items-center no-wrap wl-gap-x-sm lib-dash-bar-row">
                    <span class="text-caption wl-text-1 monospace ellipsis lib-dash-row-name">{{ b.label }}</span>
                    <div class="col lib-dash-track">
                        <div class="lib-dash-fill-amber" :style="{ width: Math.min(100, b.percent) + '%' }"></div>
                    </div>
                    <span class="text-caption wl-text-1 monospace lib-dash-row-val">{{ fmtPct(b.percent) }} · {{ b.count }}</span>
                </div>
            </div>
            <div v-if="state.dashboard.topKeys.length > 0" class="row items-center wrap q-mt-xs" style="gap: var(--space-3);">
                <span class="text-caption wl-text-2" style="font-size: var(--fs-xs);">{{ t('library.dash.topKeys') }}</span>
                <span v-for="k in state.dashboard.topKeys" :key="k.label" class="lib-dash-pill monospace">
                    <span class="text-weight-bold" :style="keyColor(k.label)">{{ k.label }}</span>
                    <b class="wl-text-1">{{ k.count }}</b>
                </span>
            </div>
        </div>
    </div>
</div>
</template>

<script lang="ts" setup>
// The Library's overview: size, analyzed share, pending work, formats, genres, BPM, keys
// (6.3, from Library.vue)
import { computed } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { keyColor } from '../../scripts/quicktag';
import { libraryState, syncLibrarySettingsAndScan, type LibraryQuickFilter } from '../../scripts/library';

const $1t = get1t();
const router = useRouter();
const { t } = useI18n();
const state = libraryState;

const pendingPills = computed(() => {
    const d = state.dashboard;
    if (!d) return [];
    const pills: { filter: LibraryQuickFilter; label: string; count: number; cls?: string }[] = [
        { filter: 'notAnalyzed', label: 'library.dash.notAnalyzed', count: d.notAnalyzedCount },
        { filter: 'noGenre', label: 'library.dash.noGenre', count: d.missingGenreCount },
        { filter: 'noBpm', label: 'library.dash.noBpm', count: d.missingBpmCount },
        { filter: 'noKey', label: 'library.dash.noKey', count: d.missingKeyCount },
        { filter: 'duplicates', label: 'library.dash.duplicates', count: d.duplicateHashCount, cls: 'lib-dash-pill-warn' },
    ];
    return pills.filter(p => p.count > 0);
});

function openPendingInTag(filter: LibraryQuickFilter) {
    $1t.loadLibraryTracksInQuickTag(filter);
    router.push('/tag');
}

const dashAnalyzedPct = computed(() => {
    const d = state.dashboard;
    if (!d || d.totalTracks === 0) return 0;
    return Math.round((d.analyzedCount / d.totalTracks) * 1000) / 10;
});
const dashLosslessPct = computed(() => {
    const d = state.dashboard;
    if (!d || d.totalTracks === 0) return 0;
    return Math.round((d.losslessCount / d.totalTracks) * 1000) / 10;
});

function fmtPct(val: number): string {
    if (!val || isNaN(val)) return '0%';
    const r = Math.round(val * 10) / 10;
    return Number.isInteger(r) ? `${r}%` : `${r.toFixed(1)}%`;
}
function fmtHours(sec: number): string {
    if (!sec || sec <= 0) return '0h';
    const totalMin = Math.round(sec / 60);
    const h = Math.floor(totalMin / 60);
    const m = totalMin % 60;
    return h > 0 ? `${h}h ${m}m` : `${m}m`;
}
function fmtBytes(bytes: number): string {
    if (!bytes || bytes <= 0) return '0 MB';
    const gb = bytes / (1024 * 1024 * 1024);
    if (gb >= 1) return `${gb.toFixed(1)} GB`;
    return `${Math.round(bytes / (1024 * 1024))} MB`;
}
</script>

<style scoped>
/* It fills the page: the cards below the first two rows sit side by side when there is room for
   two or three of them, one under another when not */
.lib-dashboard {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(14 * var(--space-7))), 1fr));
    align-items: start;
    gap: var(--space-4);
    width: 100%;
    background: rgba(18, 20, 26, 0.9);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-md);
    padding: 12px 14px;
}
.lib-dash-wide { grid-column: 1 / -1; }
.lib-dash-row-name {
    width: 128px;
    flex-shrink: 0;
    white-space: nowrap;
}
.lib-dash-row-val {
    min-width: 96px;
    flex-shrink: 0;
    text-align: right;
    white-space: nowrap;
}
.lib-dash-grid-4 {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-3);
}
.lib-dash-grid-2 {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
}
.lib-dash-card {
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: var(--radius-md);
    padding: 8px 10px;
}
.lib-dash-label {
    font-size: var(--fs-xs);
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--text-2);
}
.lib-dash-value {
    font-size: var(--fs-lg);
    font-weight: 700;
    color: var(--text-1);
    line-height: 1.25;
    margin-top: 2px;
}
.lib-dash-unit {
    font-size: var(--fs-xs);
    font-weight: 500;
    color: var(--text-2);
}
.lib-dash-sub {
    font-size: var(--fs-xs);
    color: var(--text-2);
    margin-top: 2px;
}
.lib-dash-track {
    height: 6px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: var(--radius-pill);
    overflow: hidden;
}
.lib-dash-segbar {
    display: flex;
    height: 6px;
    border-radius: var(--radius-pill);
    overflow: hidden;
    background: rgba(255, 255, 255, 0.08);
}
.lib-dash-fill-teal {
    height: 100%;
    border-radius: var(--radius-pill);
    background: linear-gradient(90deg, var(--accent), var(--accent));
}
.lib-dash-fill-amber {
    height: 100%;
    border-radius: var(--radius-pill);
    background: linear-gradient(90deg, var(--warn), var(--warn));
}
.lib-dash-fill-blue {
    height: 100%;
    border-radius: var(--radius-pill);
    background: linear-gradient(90deg, var(--info), var(--info));
}
.lib-dash-pill {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    padding: 2px 7px;
    font-size: var(--fs-xs);
    line-height: 1.4;
    border-radius: var(--radius-sm);
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.04);
    color: var(--text-1);
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease;
}
.lib-dash-pill:hover {
    background: rgba(255, 255, 255, 0.09);
    border-color: rgba(255, 255, 255, 0.22);
}
.lib-dash-pill-active {
    background: rgba(0, 210, 191, 0.2) !important;
    border-color: var(--accent) !important;
    color: var(--accent) !important;
}
.lib-dash-pill-danger {
    border-color: rgba(244, 67, 54, 0.35);
    color: var(--err);
}
.lib-dash-pill-warn {
    border-color: rgba(255, 179, 0, 0.35);
    color: var(--warn);
}
button.lib-dash-pill {
    font-family: inherit;
    outline: none;
}
button.lib-dash-pill:focus-visible {
    border-color: var(--accent);
}
.lib-dash-pill-go {
    opacity: 0.45;
    transition: opacity 0.12s ease, transform 0.12s ease;
}
.lib-dash-pill:hover .lib-dash-pill-go {
    opacity: 1;
    transform: translateX(1px);
}
.lib-dash-pill-static {
    cursor: default;
}
.lib-dash-pill-static:hover {
    background: rgba(255, 255, 255, 0.04);
    border-color: rgba(244, 67, 54, 0.35);
}
.lib-dash-bar-row {
    padding: 2px 6px;
    border-radius: var(--radius-sm);
    transition: background 0.12s ease;
}
.lib-dash-bar-row:hover {
    background: rgba(255, 255, 255, 0.05);
}
.lib-dash-bar-active {
    background: rgba(0, 210, 191, 0.14) !important;
}
</style>
