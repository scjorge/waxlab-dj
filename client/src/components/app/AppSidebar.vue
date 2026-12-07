<!-- The app's sidebar (ADR 004): the logo (Home), Library, Create, the top playlists with their
     colour and count (last: the one group whose length varies), and the collapse toggle. Items follow the route; navigation is off while the app
     is locked by a blocking task. -->
<template>
<WlSidebar :collapsed='collapsed' :label='t("nav.main")' data-test='app-sidebar'>
    <template #header>
        <router-link to='/' class='app-sidebar__logo' :aria-label='t("nav.home")' data-test='nav-home'>
            <img src='../../assets/icon.png' class='app-sidebar__mark' :class='{ spin: locked }' alt='' />
            <LogoText v-if='!collapsed' />
        </router-link>
    </template>

    <WlSidebarGroup :title='t("nav.library")' :collapsed='collapsed'>
        <WlNavItem v-for='i in library' :key='i.name' v-bind='itemProps(i)' />
    </WlSidebarGroup>

    <WlSidebarGroup :title='t("nav.create")' :collapsed='collapsed'>
        <WlNavItem v-for='i in create' :key='i.name' v-bind='itemProps(i)' />
    </WlSidebarGroup>

    <!-- Always there and filling the rest, so its box is the same with or without playlists -->
    <div class='app-sidebar__playlists' data-test='nav-playlists-area'>
        <WlSidebarGroup v-if='topPlaylists.length' :title='t("nav.playlists")' :collapsed='collapsed'>
            <button
                v-for='p in topPlaylists'
                :key='p.nodeId'
                type='button'
                class='app-sidebar__playlist'
                :class='{ "app-sidebar__playlist--on": onPlaylists && p.nodeId === playlistState.selectedNodeId, "app-sidebar__playlist--collapsed": collapsed }'
                :disabled='locked'
                :aria-label='collapsed ? p.name : undefined'
                data-test='nav-playlist'
                @click='openPlaylist(p.nodeId)'
            >
                <span class='app-sidebar__dot' :style='p.color ? { "--dot": p.color } : undefined' />
                <span v-if='!collapsed' class='app-sidebar__name ellipsis'>{{ p.name }}</span>
                <span v-if='!collapsed && p.itemCount != null' class='app-sidebar__count wl-num'>{{ p.itemCount }}</span>
                <q-tooltip v-if='collapsed' anchor='center right' self='center left'>{{ p.name }}</q-tooltip>
            </button>
        </WlSidebarGroup>
    </div>

    <template #footer>
        <q-btn
            flat dense no-caps class='full-width' color='wl-2'
            :icon='collapsed ? "mdi-chevron-double-right" : "mdi-chevron-double-left"'
            :label='collapsed ? undefined : t("nav.collapse")'
            :aria-label='collapsed ? t("nav.expand") : t("nav.collapse")'
            data-test='nav-collapse'
            @click='toggle'
        />
    </template>
</WlSidebar>
</template>

<script lang='ts' setup>
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { NAV_ITEMS, navItemFor, type NavItem } from '../../logic/shellNav';
import { useI18n } from '../../scripts/i18n';
import { get1t } from '../../scripts/onetagger';
import { playlistState } from '../../scripts/playlists';
import { exportState } from '../../stores/export';
import { playlists } from '../../stores/files';
import LogoText from '../LogoText.vue';
import { WlNavItem, WlSidebar, WlSidebarGroup, type Tone } from '../ui';

/** Playlists the sidebar lists: the first of the tree's top level */
const MAX_PLAYLISTS = 8;
/** Below this window width the sidebar starts collapsed, so the screens keep their room (ADR 004) */
const NARROW = 1280;

const props = defineProps<{ toolsPath: string }>();
const $1t = get1t();
const { t } = useI18n();
const route = useRoute();
const router = useRouter();

const locked = computed(() => $1t.lock.value.locked);
// Narrow windows collapse it until it is opened by hand (for this session); wide ones follow the
// saved choice
const narrow = ref(window.innerWidth < NARROW);
const openedNarrow = ref(false);
const collapsed = computed(() => (narrow.value ? !openedNarrow.value : !!$1t.settings.value.sidebarCollapsed));
const onResize = () => { narrow.value = window.innerWidth < NARROW; };
const active = computed(() => navItemFor(route.path));
const onPlaylists = computed(() => active.value === 'playlists');
const library = NAV_ITEMS.filter(i => i.group === 'library');
const create = NAV_ITEMS.filter(i => i.group === 'create');

const topPlaylists = computed(() => playlistState.value.nodes
    .filter(n => !n.parentId && n.kind !== 'folder')
    .sort((a, b) => a.sortOrder - b.sortOrder)
    .slice(0, MAX_PLAYLISTS));

// Export & Sync: a dot while a destination needs a look, a ring while one syncs
const exportDot = computed<Tone | undefined>(() => {
    const states = exportState.value.destinations.map(d => d.state);
    if (states.includes('failed')) return 'err';
    if (states.some(s => s === 'pending' || s === 'warnings')) return 'warn';
    return undefined;
});
const exportRunning = computed(() => exportState.value.destinations.some(d => d.state === 'running'));

function itemProps(i: NavItem) {
    return {
        to: i.name === 'tools' ? props.toolsPath : i.path,
        icon: i.icon,
        label: t(i.label),
        active: active.value === i.name,
        disabled: locked.value,
        collapsed: collapsed.value,
        dot: i.name === 'export' ? exportDot.value : undefined,
        progress: i.name === 'export' && exportRunning.value ? null : undefined,
        'data-test': `nav-${i.name}`,
    };
}

function openPlaylist(nodeId: string) {
    playlists.selectNode(nodeId);
    if (!onPlaylists.value) router.push('/playlists');
}

function toggle() {
    if (narrow.value) {
        openedNarrow.value = !openedNarrow.value;
        return;
    }
    $1t.settings.value.sidebarCollapsed = !collapsed.value;
    $1t.saveSettings(false);
}

// The playlists, once the backend is there (the sidebar shows from the first paint)
watch(() => $1t.info.value.ready, (ready) => { if (ready) playlists.loadTree(); }, { immediate: true });
onMounted(() => window.addEventListener('resize', onResize));
onBeforeUnmount(() => window.removeEventListener('resize', onResize));
</script>

<style scoped>
.app-sidebar__playlists { flex: 1 1 auto; min-height: 0; }
.app-sidebar__logo { display: flex; align-items: center; gap: var(--space-3); min-width: 0; color: inherit; text-decoration: none; }
/* The app mark: a control and a half tall, as in the old header */
.app-sidebar__mark { width: calc(1.25 * var(--control-h)); height: calc(1.25 * var(--control-h)); flex-shrink: 0; }
.app-sidebar__playlist {
    display: flex; align-items: center; gap: var(--space-4); width: 100%; min-width: 0;
    height: var(--control-h); padding: 0 var(--space-4); border: 0; border-radius: var(--radius-sm);
    background: transparent; color: var(--text-2); font-size: var(--fs-base); text-align: left; cursor: pointer;
    transition: background var(--t-fast) var(--ease), color var(--t-fast) var(--ease);
}
.app-sidebar__playlist:hover { background: var(--bg-hover); color: var(--text-1); }
.app-sidebar__playlist:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.app-sidebar__playlist:disabled { opacity: 0.4; cursor: default; }
.app-sidebar__playlist--on { background: var(--bg-active); color: var(--text-1); }
.app-sidebar__playlist--collapsed { justify-content: center; padding: 0; }
.app-sidebar__dot { flex-shrink: 0; width: var(--space-3); height: var(--space-3); border-radius: 50%; background: var(--dot, var(--text-3)); }
.app-sidebar__name { flex: 1 1 auto; min-width: 0; }
.app-sidebar__count { flex-shrink: 0; font-size: var(--fs-xs); color: var(--text-3); }
</style>
