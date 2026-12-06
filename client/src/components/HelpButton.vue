<template>
<div>

    <!-- Button -->
    <div class='help-button-container' @click='open' v-if='showButton'>
        <q-btn color='primary' class='q-px-md help-button text-bold'>
            <q-icon name='mdi-help-circle-outline' class='q-pr-xs' size='xs'></q-icon>
            {{ locale === 'pt-BR' ? 'Ajuda' : 'Help' }}
        </q-btn>
    </div>

    <!-- Dialog -->
    <WlDialog v-model='show' size='2xl' :closable='false' :separator='false' @hide='hide'>
        <div class='help-card text-left' @wheel='onHelpWheel'>

            <!-- Page controls -->
            <q-btn 
                class='help-page-icon clickable help-page-icon-forward'
                flat
                round                
                @click='page += 1'
                v-if='page < (pages-1)'
                ><q-icon name='mdi-chevron-right' size='lg'></q-icon>
            </q-btn>
            <q-btn 
                class='help-page-icon clickable help-page-icon-back'
                flat
                round
                @click='page -= 1'
                v-if='page > 0'
                ><q-icon name='mdi-chevron-left' size='lg'></q-icon>
            </q-btn>

            <component :is='helpPages[route]' v-if='helpPages[route]' :page='page' :pages='pages' />

        </div>
    </WlDialog>

</div>
</template>

<script lang='ts' setup>
import { WlDialog } from './ui';
import HelpAutotagger from './help/HelpAutotagger.vue';
import HelpLibrary from './help/HelpLibrary.vue';
import HelpTag from './help/HelpTag.vue';
import HelpRenamer from './help/HelpRenamer.vue';
import HelpLoudness from './help/HelpLoudness.vue';
import HelpEdit from './help/HelpEdit.vue';
import HelpStream from './help/HelpStream.vue';
import HelpPlaylists from './help/HelpPlaylists.vue';
import HelpDiscovery from './help/HelpDiscovery.vue';
import HelpRepair from './help/HelpRepair.vue';
import HelpConverter from './help/HelpConverter.vue';
import HelpAnalyzer from './help/HelpAnalyzer.vue';
import HelpExplorer from './help/HelpExplorer.vue';
import { computed, ref, watch, type Component } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { useRoute } from 'vue-router';

const $1t = get1t();
const { locale } = useI18n();
const $route = useRoute();
const show = ref(false);
const page = ref(0);
const helpPages: Record<string, Component> = {
    autotagger: HelpAutotagger,
    library: HelpLibrary,
    tag: HelpTag,
    renamer: HelpRenamer,
    loudness: HelpLoudness,
    edit: HelpEdit,
    stream: HelpStream,
    playlists: HelpPlaylists,
    discovery: HelpDiscovery,
    repair: HelpRepair,
    converter: HelpConverter,
    analyzer: HelpAnalyzer,
    explorer: HelpExplorer,
};

// The Library's Export & Sync tab opens on its own page
function open() {
    page.value = $route.path.startsWith('/library/export') ? 1 : 0;
    show.value = true;
}

// Hide help
function hide() {
    page.value = 0;
    $1t.helpDialog.value.open = false;
    $1t.helpDialog.value.route = undefined;
}

// Global override for homescreen
const route = computed(() => {
    if ($1t.helpDialog.value.route) return $1t.helpDialog.value.route;
    return $route.path?.substring(1)?.split("/")[0];
});

// Get page count
const pages = computed(() => {
    if (['renamer', 'converter', 'analyzer', 'repair'].includes(route.value)) return 1;
    if (route.value == 'edit') return 3;
    return 2;
});

// Show/Hide help button

const showButton = computed(() => {
    if ($1t.helpDialog.value.open || !route.value || 
            $route.path.includes('/status') || !$1t.settings.value.helpButton) return false;
    return true;
});

let lastWheelAt = 0;
function onHelpWheel(e: WheelEvent) {
    if (pages.value <= 1) return;
    const now = Date.now();
    if (now - lastWheelAt < 220) return;
    const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(delta) < 8) return;
    if (delta > 0 && page.value < pages.value - 1) {
        page.value += 1;
        lastWheelAt = now;
        e.preventDefault();
    } else if (delta < 0 && page.value > 0) {
        page.value -= 1;
        lastWheelAt = now;
        e.preventDefault();
    }
}

// Open/close globally
watch(() => $1t.helpDialog.value.open, () => {
    if ($1t.helpDialog.value.open) {
        show.value = true;
    }
});
</script>

<style src='./HelpButton.css'></style>
