<!-- A connected platform's left column: the account in a header as tall as the main column's,
     the search and the library (playlists, albums, liked songs). Emits settings for the
     connection settings dialog. -->
<template>
<div class='stream-sidebar column no-wrap'>
    <div class='stream-head'>
        <q-icon :name='info.icon' size='18px' :style='`color: ${info.color}`'></q-icon>
        <div class='col ellipsis text-weight-bold'>{{p.status?.user ?? (p.status?.hasApiKey ? t('stream.apiKeyChip', { name: info.name }) : info.name)}}</div>
        <q-btn v-if='platform == "spotify" || platform == "tidal"' flat round dense size='sm' icon='mdi-cog-outline' color='wl-2' :aria-label='t("stream.connSettings")'>
            <q-menu>
                <q-list dense class='stream-menu'>
                    <q-item v-for='item in menu' :key='item.label' clickable v-close-popup @click='item.click'>
                        <q-item-section side><q-icon :name='item.icon' size='xs'></q-icon></q-item-section><q-item-section>{{ item.label }}</q-item-section>
                    </q-item>
                </q-list>
            </q-menu>
        </q-btn>
    </div>

    <div class='stream-sidebar__search'>
        <q-input v-model='p.query' dense filled :placeholder='t("stream.searchOrLink")' @keyup.enter='search(platform, p.query)'>
            <template v-slot:prepend><q-icon name='mdi-magnify' size='xs'></q-icon></template>
        </q-input>
    </div>

    <div class='col scroll stream-sidebar__list' :style='dockRoom'>
        <div v-if='p.libraryLoading' class='text-center q-my-md'><q-spinner color='primary' size='sm'></q-spinner></div>
        <div v-if='!p.libraryLoading && !p.libraryLoaded && p.status?.connected' class='text-center q-my-md'>
            <div class='text-caption wl-text-2'>{{ t('stream.libNotLoaded') }}</div>
            <q-btn flat dense size='sm' color='primary' icon='mdi-refresh' :label='t("stream.load")' @click='loadLibrary(platform)'></q-btn>
        </div>
        <q-list dense>
            <q-item
                v-for='c in p.library' :key='c.kind + c.id' clickable dense
                :active='p.view.type == "collection" && p.view.collection.id == c.id' active-class='stream-active'
                :class='{"stream-locked": c.locked}' class='stream-sidebar__item'
                @click='openCollection(c)'
            >
                <q-item-section avatar class='stream-col-avatar'>
                    <img v-if='c.art' :src='c.art' class='stream-thumb'>
                    <q-icon v-else :name='c.kind == "liked" ? "mdi-heart" : "mdi-playlist-music"' :color='c.kind == "liked" ? "primary" : "wl-2"'></q-icon>
                </q-item-section>
                <q-item-section>
                    <q-item-label class='ellipsis wl-text-1'>{{c.name}}</q-item-label>
                    <q-item-label caption class='ellipsis'>{{c.subtitle ?? ''}}<span v-if='c.count != null'> · {{c.count}}</span></q-item-label>
                </q-item-section>
                <q-item-section v-if='c.locked' side>
                    <q-icon name='mdi-lock-outline' size='xs' color='wl-3'><q-tooltip>{{ t('stream.lockedPlaylistTip', { name: info.name }) }}</q-tooltip></q-icon>
                </q-item-section>
            </q-item>
        </q-list>
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed } from 'vue';
import { useI18n } from '../../scripts/i18n';
import { streamPlayer } from '../../scripts/streamplayer';
import { PLATFORMS, Platform, streamState, streamSend, loadLibrary, openCollection, search } from '../../scripts/stream';

const props = defineProps<{ platform: Platform }>();
const emit = defineEmits<{ (e: 'settings'): void }>();
const { t } = useI18n();

const p = computed(() => streamState.value.platforms[props.platform]);
const info = computed(() => PLATFORMS.find(x => x.id == props.platform)!);

/// The cog menu: what applies to this platform and its state
const menu = computed(() => [
    { show: !!p.value.status?.connected, icon: 'mdi-refresh', label: t('stream.reloadLib'), click: () => loadLibrary(props.platform) },
    { show: props.platform == 'spotify', icon: 'mdi-key-outline', label: t('stream.connSettings'), click: () => emit('settings') },
    { show: !!p.value.status?.connected, icon: 'mdi-logout', label: t('stream.disconnect'), click: () => streamSend('streamLogout', { platform: props.platform }) },
].filter(i => i.show));

/// The player dock floats over the bottom of the column: the list ends above it
const dockRoom = computed(() => streamPlayer.value.track ? { paddingBottom: `${streamPlayer.value.dockHeight + 16}px` } : undefined);
</script>

<style scoped>
.stream-sidebar {
    width: 280px; flex-shrink: 0; height: 100%; min-height: 0;
    background: var(--bg-1); border-right: 1px solid var(--line-strong);
}
.stream-sidebar__search { padding: var(--space-4) var(--space-4) var(--space-3); }
.stream-sidebar__list { padding: 0 var(--space-3) var(--space-4); }
.stream-sidebar__item { border-radius: var(--radius-sm); padding: var(--space-2) var(--space-3); }
.stream-sidebar__item + .stream-sidebar__item { margin-top: var(--space-1); }
/* The cog menu fits its longest item ("Connection settings") on one line */
.stream-menu { min-width: 160px; }
/* The thumbnail column of the library list */
.stream-col-avatar { min-width: 36px; }
.stream-locked { opacity: 0.55; }
</style>
