<template>
<div class='index-container' oncontextmenu="return false;">

    <!-- Background -->
    <img src='../assets/bg.jpg' class='bg-image' ref='bgImage'>

    <!-- Welcome -->
    <div class='flex flex-center column'>
        <img src="../assets/logo.svg" height='125' style='margin-top: 5%;'>
        
        
        <div class='q-pt-md text-center text-h6 wl-text-1 text-weight-medium'>{{ t('home.subtitle') }}</div>
        
        <div class='q-pt-lg text-subtitle1 text-bold wl-text-1'>WaxLab DJ · {{ t('home.version') }} {{$1t.info.value.version}}</div>
        <div class='q-pt-xs q-pb-sm text-caption wl-text-2'>
            {{ t('home.tagline') }}
        </div>

        <div class="getting-started-cards q-px-lg q-pb-xl">
            <q-carousel
                v-model='slide'
                transition-prev='slide-right'
                transition-next='slide-left'
                swipeable
                animated
                control-color='primary'
                navigation
                arrows
                padding
                infinite
                height='auto'
                class='bg-transparent home-carousel'
                @wheel.prevent='onCarouselWheel'
            >
                <q-carousel-slide
                    v-for='(group, gi) in slideGroups'
                    :key='gi'
                    :name='gi'
                    class='q-pa-sm'
                >
                    <div class="home-grid">
                        <div v-for='card in group' :key='card.route' class='home-cell flex'>
                            <q-card class='home-card rounded-borders full-width column justify-between'>
                                <q-card-section>
                                    <div class='row items-center wl-gap-xs text-primary text-bold text-subtitle2'>
                                        <q-icon :name='card.icon' size='18px' />
                                        <span>{{ card.title }}</span>
                                    </div>
                                    <div class='wl-text-1 text-subtitle2 q-pt-sm' style='line-height: 22px'>
                                        {{ t(card.descKey) }}
                                    </div>
                                </q-card-section>
                                <q-card-actions class='q-px-md q-pb-md q-pt-none'>
                                    <q-btn dense unelevated color='primary' class='rounded-borders q-px-sm text-black text-weight-medium text-caption' @click='help(card.route)'>
                                        {{ t('home.readMore') }}
                                    </q-btn>
                                </q-card-actions>
                            </q-card>
                        </div>
                    </div>
                </q-carousel-slide>
            </q-carousel>
        </div>
    </div>

</div>
</template>

<script lang='ts' setup>
import { computed, ref } from 'vue';
import { get1t } from '../scripts/onetagger.js';
import { useI18n } from '../scripts/i18n';

const $1t = get1t();
const { t } = useI18n();
const slide = ref(0);

const cards = [
    { title: 'AUTO TAG', icon: 'mdi-tag-multiple', descKey: 'home.atDesc', route: 'autotagger' },
    { title: 'AUTO RENAME', icon: 'mdi-file-edit-outline', descKey: 'home.rnDesc', route: 'renamer' },
    { title: 'LOUDNESS', icon: 'mdi-volume-high', descKey: 'home.lnDesc', route: 'loudness' },
    { title: 'CONVERTER', icon: 'mdi-swap-horizontal', descKey: 'home.cvDesc', route: 'converter' },
    { title: 'ANALYZER', icon: 'mdi-sine-wave', descKey: 'home.anDesc', route: 'analyzer' },
    { title: 'STUDIO', icon: 'mdi-flash', descKey: 'home.qtDesc', route: 'tag' },
    { title: 'EDIT', icon: 'mdi-content-cut', descKey: 'home.edDesc', route: 'edit' },
    { title: 'STREAM', icon: 'mdi-music-note-plus', descKey: 'home.stDesc', route: 'stream' },
];

const slideGroups = computed(() => {
    const groups: typeof cards[] = [];
    for (let i = 0; i < cards.length; i += 3) {
        groups.push(cards.slice(i, i + 3));
    }
    return groups;
});

let lastCarouselWheelAt = 0;
function onCarouselWheel(e: WheelEvent) {
    const total = slideGroups.value.length;
    if (total <= 1) return;
    const now = Date.now();
    if (now - lastCarouselWheelAt < 220) return;
    const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(delta) < 8) return;
    lastCarouselWheelAt = now;
    if (delta > 0) {
        slide.value = (slide.value + 1) % total;
    } else {
        slide.value = (slide.value - 1 + total) % total;
    }
}

function help(route: string) {
    $1t.helpDialog.value.route = route;
    $1t.helpDialog.value.open = true;
}
</script>

<style>
/* The home cards: one, two or three per row at Quasar's sm / md breakpoints, centred, with the
   24 px gap the column gutters gave (gap instead of their negative margins) */
.home-grid { display: flex; flex-wrap: wrap; justify-content: center; gap: var(--space-6); }
.home-cell { flex: 0 0 100%; }
@media (min-width: 600px) { .home-cell { flex-basis: calc((100% - var(--space-6)) / 2); } }
@media (min-width: 1024px) { .home-cell { flex-basis: calc((100% - 2 * var(--space-6)) / 3); } }

.index-container {
    overflow-x: hidden;
    overflow-y: auto;
    height: calc(100vh - 59px);
}
.getting-started-cards {
    position: relative;
    margin-top: 28px;
    width: 100%;
    max-width: 1180px;
}
.home-card {
    background: rgba(24, 24, 24, 0.88);
    border: 1px solid rgba(255, 255, 255, 0.08);
    min-height: 195px;
}
.home-carousel {
    padding-bottom: 36px;
}
.bg-image {
    position: fixed;
    top: 0;
    left: 0;
    width: 100vw;
    height: 100vh;
    object-fit: cover;
    object-position: center;
    z-index: -100;
    animation: anim 30s infinite;
}
.doc-link {
    color: var(--q-primary);
    text-decoration-line: underline;
}
.doc-link:hover {
    color: var(--text-1);
    text-decoration-line: underline;
}

@keyframes anim {
    0% {
    transform: scale(1,1);
    }
    50% {
    transform: scale(1.05,1.05);
    }
    100% {
    transform: scale(1,1);
    }
}
</style>