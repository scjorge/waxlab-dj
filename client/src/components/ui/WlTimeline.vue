<!-- A history: one dot per event in its state colour, a title, a caption and when.
     <WlTimeline :items='[{ id: 1, title: "Synced 120 tracks", time: "2 min ago", tone: "ok" }]' />
     Props: items ({ id, title, caption?, time?, tone? }[]). Slot item (props: item) replaces the
     text of an item. -->
<template>
<ol class='wl-timeline'>
    <li v-for='item in items' :key='item.id' class='wl-timeline__item' :class='toneClass(item.tone ?? "faint")'>
        <span class='wl-timeline__dot' />
        <div class='wl-timeline__body'>
            <slot name='item' :item='item'>
                <div class='wl-timeline__head'>
                    <span class='wl-timeline__title ellipsis'>{{ item.title }}</span>
                    <span v-if='item.time' class='wl-timeline__time wl-num'>{{ item.time }}</span>
                </div>
                <div v-if='item.caption' class='wl-timeline__caption'>{{ item.caption }}</div>
            </slot>
        </div>
    </li>
</ol>
</template>

<script lang='ts' setup>
import { toneClass, type Tone } from './tone';

export interface TimelineItem {
    id: string | number;
    title: string;
    caption?: string;
    time?: string;
    tone?: Tone;
}

defineProps<{ items: TimelineItem[] }>();
</script>

<style scoped>
.wl-timeline { margin: 0; padding: 0; list-style: none; min-width: 0; }
.wl-timeline__item { position: relative; display: flex; gap: var(--space-4); padding-bottom: var(--space-4); min-width: 0; }
/* The line that joins the dots */
.wl-timeline__item:not(:last-child)::before {
    content: ''; position: absolute; left: calc(var(--space-2) - 0.5px); top: var(--space-5); bottom: 0;
    width: 1px; background: var(--line-strong);
}
.wl-timeline__dot {
    flex-shrink: 0; width: var(--space-3); height: var(--space-3); margin-top: var(--space-2);
    border-radius: 50%; background: var(--tone); box-shadow: 0 0 0 3px color-mix(in srgb, var(--tone) 20%, transparent);
}
.wl-timeline__body { flex: 1 1 auto; min-width: 0; }
.wl-timeline__head { display: flex; align-items: baseline; gap: var(--space-3); min-width: 0; }
.wl-timeline__title { flex: 1 1 auto; min-width: 0; font-size: var(--fs-base); font-weight: 500; }
.wl-timeline__time { flex-shrink: 0; font-size: var(--fs-xs); color: var(--text-3); }
.wl-timeline__caption { font-size: var(--fs-sm); color: var(--text-2); }
</style>
