// Tag screen lifecycle: Quick Tag events (save prompt, track navigation and selection, loads,
// delete, tool requests from other screens), first load and scroll restore, and what is saved on leave.
import { onMounted, onUnmounted, watch } from 'vue';
import { libraryState, loadAnalyzedPaths, registerLibraryEvents } from '../../scripts/library';
import type { QuickTagView } from './context';

export function useQtLifecycle(view: QuickTagView) {
    const {
        $1t, $q, t, rt, onManualTag, openAutoRenameDialog, openLoudnessDialog, openAnalyzerDialog,
        openRepairDialog, isPlaylistLoaded, isSpecialCollection, refreshActivePlaylist,
        syncActivePlaylistWithState, onConvertOrBatch, saveDialog, noteDialog, sortDescending, sortOption,
        saveDialogCallback, filterTracks, findIndex, onEditTags, generatePlaylist, virtualScrollRef,
        tracklist, scrollToIndex, fixTracklistWidth, resizeListener, tracks, saveButton, updateQtRootHeight,
        onBeforeUnloadSave
    } = view;

    onMounted(() => {
        window.addEventListener('beforeunload', onBeforeUnloadSave);
        updateQtRootHeight();
        rt.layoutResizeObserver = new ResizeObserver(updateQtRootHeight);
        const header = document.querySelector('.q-header');
        const footer = document.querySelector('.q-footer');
        if (header) rt.layoutResizeObserver.observe(header);
        if (footer) rt.layoutResizeObserver.observe(footer);
        $1t.onQuickTagEvent = (action, data) => {
            switch (action) {
                // Save dialog
                case 'onUnsavedChanges':
                    // Autosave enabled
                    if ($1t.settings.value.quickTag.autosave) {
                        saveDialogCallback(true);
                        return;
                    }

                    saveDialog.value = true;
                    setTimeout(() => {
                        saveButton.value?.$el.focus()
                    }, 100);
                    break;

                // Note tag updated
                case 'onNoteTag':
                    noteDialog.value = true;
                    break;

                // Change track position relatively
                case 'changeTrack': {
                    const offset = data.offset as number;
                    // Get largest index from selected tracks
                    const i = findIndex(offset > 0);
                    // Load next track (clamped to list bounds for multi-track jumps)
                    if (tracks.value.length > 0) {
                        if (i === -1) {
                            const initialIdx = offset > 0 ? Math.min(tracks.value.length - 1, offset - 1) : 0;
                            $1t.loadQTTrack(tracks.value[initialIdx], data.force??false);
                        } else {
                            const targetIdx = Math.max(0, Math.min(tracks.value.length - 1, i + offset));
                            if (targetIdx !== i) {
                                $1t.loadQTTrack(tracks.value[targetIdx], data.force??false);
                            }
                        }
                    }
                    break;
                }

                // Add track to selection
                case 'addTrack': {
                    let offset = data.offset as number;

                    // Update cursor
                    if (offset == 0 || $1t.quickTag.value.track.tracks.length == 0) {
                        break;
                    }
                    if ($1t.quickTag.value.track.tracks.length == 1) {
                        rt.selectionCursor = findIndex();
                    }
                    const i = rt.selectionCursor;

                    // Save directions and offsets to make the shift select working
                    const normOffset = Math.min(Math.max(offset, -1), 1);
                    if ($1t.quickTag.value.track.tracks.length > 1 && rt.selectionDirection != 0 && rt.selectionDirection != normOffset) {
                        offset = 0;
                    }

                    // Load next track
                    if (i != -1 && (i + offset) != tracks.value.length && (i + offset) >= 0) {
                        // Save correct direction and offset
                        rt.selectionCursor = i + offset;
                        rt.selectionDirection = normOffset;

                        $1t.toggleQTTrack(tracks.value[i + offset]);
                    }
                    break;
                }

                case 'focusSearch':
                    break

                case 'quickTagLoad':
                    if (isPlaylistLoaded.value) {
                        sortOption.value = '';
                        sortDescending.value = false;
                    }
                    if ($1t.pendingQuickTagTool && $1t.quickTag.value.tracks.length > 0 && !$1t.lock.value.locked) {
                        const pending = $1t.pendingQuickTagTool;
                        $1t.pendingQuickTagTool = null;
                        setTimeout(() => {
                            if (pending.tool === 'manual-tag') onManualTag(pending.paths);
                            else if (pending.tool === 'auto-rename') openAutoRenameDialog(pending.paths);
                            else if (pending.tool === 'loudness') openLoudnessDialog(pending.paths);
                            else if (pending.tool === 'convert') onConvertOrBatch(pending.paths);
                            else if (pending.tool === 'analyzer') openAnalyzerDialog(pending.paths);
                            else if (pending.tool === 'repair') openRepairDialog(pending.paths);
                        }, 60);
                    }
                    if (rt.pendingRestorePaths.length > 0 && $1t.quickTag.value.tracks.length > 0 && !$1t.lock.value.locked) {
                        const restoreSet = new Set(rt.pendingRestorePaths);
                        rt.pendingRestorePaths = [];
                        const matched = $1t.quickTag.value.tracks.filter(t => restoreSet.has(t.path));
                        if (matched.length > 0) {
                            setTimeout(() => {
                                $1t.loadQTTrack(matched[0], true);
                                for (let i = 1; i < matched.length; i++) {
                                    $1t.toggleQTTrack(matched[i]);
                                }
                            }, 50);
                            return;
                        }
                    }
                    if ($1t.settings.value.quickTag.trackIndex == -1 || $1t.quickTag.value.tracks.length == 0 || $1t.lock.value.locked) return;
                    // Reload last opened track track
                    setTimeout(() => {
                        $1t.loadQTTrack($1t.quickTag.value.tracks[$1t.settings.value.quickTag.trackIndex]);
                        $1t.settings.value.quickTag.trackIndex = -1;
                    }, 50);

                    break;

                case 'onDeleteTrack':
                    // Confirm dialog
                    $q.dialog({
                        title: t('qt.deleteTitle'),
                        message: t('qt.deleteMessage'),
                        persistent: false,
                        ok: {
                            color: 'red'                        
                        },
                        cancel: {
                            color: ''
                        }
                    }).onOk(() => {
                        $1t.player.value.stop();
                        $1t.send('deleteFiles', { paths: $1t.quickTag.value.track.tracks.map(t => t.path) });
                        setTimeout(() => {
                            $1t.quickTag.value.track.removeAll();
                            $1t.loadQuickTag();
                        }, 50);
                    });
                    break;

                case 'quickTagSaved':
                    filterTracks();
                    break;

                // Manual tag trigger
                case 'onManualTag':
                    onManualTag(data.path);
                    return;
                case 'onEditTags':
                    onEditTags(data.path);
                    return;

                case 'generatePlaylist':
                    generatePlaylist();
                    break;

                default:
                    console.log(`Unknown QT Event: ${action} ${data}`);
                    break;
            }
        }

        // Restore sort state (keep unsorted order when a playlist is active)
        if (libraryState.tracks.length === 0 && !libraryState.loading) {
            registerLibraryEvents();
            loadAnalyzedPaths();
        }
        if (isPlaylistLoaded.value) {
            sortOption.value = '';
            sortDescending.value = false;
        } else {
            sortOption.value = $1t.settings.value.quickTag.sortOption || 'title';
            sortDescending.value = $1t.settings.value.quickTag.sortDescending === true;
        }

        // Load tracks only if not already loaded for the current folder or active playlist/saved collection
        if (!isSpecialCollection.value && $1t.settings.value.path && ($1t.quickTag.value.tracks.length === 0 || $1t.quickTag.value.loadedPath !== $1t.settings.value.path)) {
            $1t.loadQuickTag();
        } else if (isPlaylistLoaded.value && ($1t.quickTag.value.tracks.length === 0 || syncActivePlaylistWithState())) {
            if ($1t.quickTag.value.tracks.length === 0) refreshActivePlaylist();
        } else if ($1t.quickTag.value.tracks.length > 0) {
            filterTracks(true);
            setTimeout(() => {
                fixTracklistWidth(true);
                const savedIdx = $1t.quickTag.value.scrollIndex;
                if (savedIdx > 0 && virtualScrollRef.value?.scrollTo) {
                    virtualScrollRef.value.scrollTo(savedIdx, 'start');
                } else if ($1t.quickTag.value.track.tracks.length > 0) {
                    const idx = findIndex();
                    if (idx >= 0) scrollToIndex(idx);
                }
            }, 80);
        }
    });

    onUnmounted(() => {
        if (rt.qtAutosaveTimer) {
            window.clearTimeout(rt.qtAutosaveTimer);
            rt.qtAutosaveTimer = undefined;
        }
        window.removeEventListener('beforeunload', onBeforeUnloadSave);
        if ($1t.settings.value.quickTag.autosave && $1t.quickTag.value.track.isChanged()) {
            $1t.saveQTTrack();
        }
        if (tracklist.value) {
            $1t.quickTag.value.scrollTop = tracklist.value.scrollTop;
        }
        rt.layoutResizeObserver?.disconnect();
        rt.layoutResizeObserver = null;
        // Save track index if single
        if ($1t.quickTag.value.track.tracks.length == 1) {
            $1t.settings.value.quickTag.trackIndex = $1t.quickTag.value.tracks.findIndex((t) => $1t.quickTag.value.track.tracks[0].path == t.path);
        } else {
            $1t.settings.value.quickTag.trackIndex = -1;
        }

        // Save sorting
        $1t.settings.value.quickTag.sortOption = sortOption.value;
        $1t.settings.value.quickTag.sortDescending = sortDescending.value;

        // Unregister listener
        window.removeEventListener('resize', resizeListener);
        window.removeEventListener('panelresize', resizeListener);
    });

    /// Scroll to position
    watch($1t.quickTag.value.track, () => {
        if ($1t.quickTag.value.track.tracks.length != 1) return;
        const index = tracks.value.findIndex((t) => $1t.quickTag.value.track.tracks[0].path == t.path);
        scrollToIndex(index);
    });
}
