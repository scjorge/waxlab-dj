// Keyboard shortcuts (6.1)
import { isJKey, isKKey } from '../logic/keys';
import { Dialog } from 'quasar';
import router from '../scripts/router';
import { Keybind } from '../scripts/utils';
import { t } from '../scripts/i18n';
import DevToolsVue from '../components/DevTools.vue';
import { settings } from './settings';
import { player } from './player';
import { quickTag, quickTagHooks, saveQTTrack, toggleSavedTrack } from './quicktag';
import { notify } from '../scripts/notify';

/** Callbacks between screens (one owner each) */
export const keyboardHooks: {
    /** Ctrl/Cmd+S while the tag editor is open */
    tagEditorSave: (() => void) | null;
} = {
    tagEditorSave: null,
};

/** Listen on the window (capture phase, so Space/Alt+Arrows are caught before scrollable containers) */
export function installKeyboard() {
    window.addEventListener('keydown', (e) => {
        const target = e.target as HTMLElement | null;
        if (target && (target.nodeName == "INPUT" || target.nodeName == "TEXTAREA" || target.nodeName == "SELECT" || target.isContentEditable)) return true;

        // Dev tools
        if (e.key == 'F3') {
            Dialog.create({ component: DevToolsVue });
            e.preventDefault();
            e.stopPropagation();
            return true;
        }

        // R-042: an open dialog gets its keys (Escape closes it, arrows and Space stay in it); the
        // shortcuts of the screen behind it wait until it closes. The tag editor's Ctrl+S is the
        // one shortcut that belongs to a dialog
        if (document.querySelector('.q-dialog')) {
            if (handleTagEditorSave(e)) {
                e.preventDefault();
                e.stopPropagation();
            }
            return true;
        }

        if (handleKeyDown(e)) {
            e.preventDefault();
            e.stopPropagation();
            return false;
        }
    }, true);
}

function togglePlay() {
    if (player.value.playing)
        player.value.pause();
    else
        player.value.play();
}

function seekBy(ms: number) {
    const pos = player.value.position + ms;
    player.value.seek(Math.min(Math.max(pos, 0), player.value.duration));
}

/** Handle a key; true when it was a shortcut */
export function handleKeyDown(event: KeyboardEvent): boolean {
    const onTag = router.currentRoute.value.path.startsWith('/tag');
    const qt = quickTag.value;
    const emit = quickTagHooks.onQuickTagEvent;

    // Space is always Play/Pause on Quick Tag when a track is loaded
    if (event.code == "Space" && onTag && (player.value.path || qt.track.hasTracks())) {
        togglePlay();
        return true;
    }

    // M toggles bookmark/saved status for the track currently loaded in the player
    if (event.code == "KeyM" && !event.ctrlKey && !event.metaKey && !event.altKey && player.value.path) {
        toggleSavedTrack(player.value.path);
        return true;
    }

    // QT Keybinds (only active on Quick Tag route)
    if (onTag && (qt.track.hasTracks() || qt.tracks.length > 0)) {
        // A loaded playlist: C and its reorder mode (arrows move the track) come first
        if (quickTagHooks.onPlaylistKey?.(event, boundByUser(event))) return true;

        // Arrow keys
        if (event.key.startsWith('Arrow') || event.code.startsWith('Arrow')) {
            if (qt.track.hasTracks()) {
                // Seek audio
                if (event.key == 'ArrowLeft' || event.code == 'ArrowLeft') seekBy(-10000);
                if (event.key == 'ArrowRight' || event.code == 'ArrowRight') seekBy(30000);
            }

            // Skip tracks using arrow keys (hold Alt/Option or Ctrl/Cmd to jump 10 tracks)
            const step = (event.altKey || event.ctrlKey || event.metaKey) ? 10 : 1;
            const action = event.shiftKey && qt.track.hasTracks() ? 'addTrack' : 'changeTrack';
            if (event.key == 'ArrowUp' || event.code == 'ArrowUp') {
                emit(action, { offset: -step });
            }
            if (event.key == 'ArrowDown' || event.code == 'ArrowDown') {
                emit(action, { offset: step });
            }
            return true;
        }

        // Optional H/J/K/L Vim-style navigation (H = left, J = down, K = up, L = right)
        if (event.code == 'KeyH' && !event.altKey && qt.track.hasTracks()) {
            seekBy(-10000);
            return true;
        }
        if (event.code == 'KeyL' && !event.altKey && qt.track.hasTracks()) {
            seekBy(30000);
            return true;
        }
        const isJ = isJKey(event);
        const isK = isKKey(event);
        if (isJ || isK) {
            const step = (event.altKey || event.ctrlKey || event.metaKey) ? 10 : 1;
            const offset = isK ? -step : step;
            emit(event.shiftKey && qt.track.hasTracks() ? 'addTrack' : 'changeTrack', { offset });
            return true;
        }

        // Play pause
        if (event.code == "Space") {
            togglePlay();
            return true;
        }

        // Save
        if (event.code == "KeyS" && (event.ctrlKey || event.metaKey)) {
            saveQTTrack().then(() => {
                notify(t('qt.trackSaved'), { timeout: 3000 });
            });
            return true;
        }

        const qs = settings.value.quickTag;
        // Note tag
        if (Keybind.check(event, qs.noteTag.keybind)) {
            emit('onNoteTag');
        }
        // Moods
        qs.moods.forEach((mood) => {
            if (Keybind.check(event, mood.keybind)) {
                qt.track!.mood = mood.mood;
            }
        });
        // Genres
        qs.genres.forEach((genre) => {
            if (Keybind.check(event, genre.keybind)) {
                qt.track!.toggleGenre(genre.genre);
            }
        });
        // Energy
        for (let i = 0; i < 5; i++) {
            if (Keybind.check(event, qs.energyKeys[i])) {
                qt.track.energy = i + 1;
                return true;
            }
        }
        // Custom values
        qs.custom.forEach((tag, tagIndex) => {
            for (let i = 0; i < tag.values.length; i++) {
                if (Keybind.check(event, tag.values[i].keybind)) {
                    qt.track!.toggleCustom(tagIndex, tag.values[i].val);
                }
            }
        });

        // Delete tracks
        if ((event.code == "Delete" || event.code == 'Backspace') && (event.ctrlKey || event.metaKey)) {
            emit('onDeleteTrack');
        }

        return true;
    }

    return handleTagEditorSave(event);
}

/** A Tag keybind (note, mood, genre, energy, custom value) uses this key */
function boundByUser(event: KeyboardEvent): boolean {
    const qs = settings.value.quickTag;
    return Keybind.check(event, qs.noteTag.keybind) === true
        || qs.moods.some(m => Keybind.check(event, m.keybind))
        || qs.genres.some(g => Keybind.check(event, g.keybind))
        || qs.energyKeys.some(k => Keybind.check(event, k))
        || qs.custom.some(tag => tag.values.some(v => Keybind.check(event, v.keybind)));
}

/** Ctrl/Cmd+S while the tag editor is open */
function handleTagEditorSave(event: KeyboardEvent): boolean {
    if (event.code == "KeyS" && (event.ctrlKey || event.metaKey) && keyboardHooks.tagEditorSave) {
        keyboardHooks.tagEditorSave();
        return true;
    }
    return false;
}
