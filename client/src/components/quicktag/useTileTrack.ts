// What the two QuickTag track tiles (`QuickTagTile`, `QuickTagTileThin`) share: the track they
// show, whether it is selected, its mood chip and removing a custom tag or note chip.
import { computed, type Ref } from 'vue';
import { get1t } from '../../scripts/onetagger';
import type { CustomTagInfo, QTTrack } from '../../scripts/quicktag';

export function useTileTrack(inputTrack: Ref<QTTrack>) {
    const $1t = get1t();

    /** The selected copy of the track when there is one (it holds the unsaved edits), else the track */
    const shown = computed(() => $1t.quickTag.value.track.getTrack(inputTrack.value.path) ?? inputTrack.value);
    const selected = computed(() => $1t.quickTag.value.track.isSelected(shown.value));

    /** The mood as configured; an unknown one is drawn outlined */
    function getMood(name?: string) {
        if (!name) return;
        const mood = $1t.settings.value.quickTag.moods.find(m => m.mood == name);
        if (mood) {
            mood.outline = false;
            return mood;
        }
        return { mood: name, color: 'white', outline: true };
    }

    /** Remove a custom tag chip, or one value of the note (only on a selected track) */
    function removeCustom(tag: CustomTagInfo) {
        if (!selected.value) return;
        if (tag.type === 'custom') {
            shown.value.removeCustom(tag.index, tag.value);
            return;
        }
        const values = shown.value.getNote().split(',')
            .map(n => n.trim())
            .filter(n => n && n != tag.value);
        shown.value.setNote(values.join(', ')); // the space after the comma
    }

    return { shown, selected, getMood, removeCustom };
}
