// Edit projects: the projects hub (folders, grid / list), create / open / rename / delete, save and
// autosave, loading a saved project, and the mixdown export.
import { computed, ref } from 'vue';
import { TRACK_COLORS, defaultClipFx, clipTempoRatio, uid, EditProjectSummary, ProjectFolder } from '../../logic/editModel';
import type { EditEvent, MixdownClip } from '../../generated/protocol';
import { LEGACY_FOLDERS_KEY, addedFolderId, keptSelection, legacyFoldersPayload, projectsInFolder } from '../../logic/editFolders';
import { send } from '../../stores/connection';
import { exportOptions, renderProgress, renderTargets, rememberExportOptions } from '../../stores/editExport';
import type { EditState } from './editState';
import type { EditorLinks } from './links';
import { notify } from '../../scripts/notify';

export function createEditProjects(d: EditState & EditorLinks) {
    const {
        tracks, clips, activeTrackId, selectedClipIds, rangeSelection, undoStack, redoStack, bufferCache,
        trackMixNodes, decodingCount, exporting, exportRange, loop, metronome, playheadSec, markerSec, bpm, snapToGrid,
        gridDiv, exportFileName, showFx, projectsList, currentProjectId,
        currentProjectName, currentProjectCopyAudio, savingProject, newProjectName, importWaiters,
        stretchCache, viewStart, viewEnd, scrollY, $1t, t, $q, rt,
    } = d;

    function exportMixdown() {
        if (exporting.value) return;
        const active: MixdownClip[] = [];
        for (const tr of tracks.value) {
            if (!d.isTrackAudible(tr)) continue;
            for (const c of clips.value.filter(cl => cl.trackId === tr.id)) {
                active.push({
                    path: c.path,
                    trackId: tr.id,
                    trackName: tr.name,
                    timelineStart: c.timelineStart,
                    trimStart: c.trimStart,
                    trimEnd: c.trimEnd,
                    fadeIn: c.fadeIn,
                    fadeOut: c.fadeOut,
                    gainDb: c.gainDb + tr.volumeDb,
                    pan: tr.pan,
                    normalize: c.normalize,
                    loudnessLufs: c.loudnessLufs ?? -14,
                    comp: c.comp,
                    hpfHz: c.hpfHz,
                    lpfHz: c.lpfHz,
                    eqLowDb: c.eqLowDb,
                    eqMidDb: c.eqMidDb,
                    eqHighDb: c.eqHighDb,
                    delayMix: c.delayMix,
                    delayMs: c.delayMs,
                    reverbMix: c.reverbMix,
                    tempoRatio: clipTempoRatio(c),
                    preservePitch: c.preservePitch,
                    pitchSemitones: c.pitchSemitones || 0,
                });
            }
        }
        if (active.length === 0) {
            notify(t('edit.noActiveClipsExport'), { tone: 'warning' });
            return;
        }
        const range = exportRange.value === 'loop' && rangeSelection.value
            ? { startSec: rangeSelection.value.startSec, endSec: rangeSelection.value.endSec }
            : null;
        rememberExportOptions();
        exporting.value = true;
        renderProgress.value = 0;
        send('editMixdown', {
            clips: active,
            options: exportOptions.value,
            outputDir: d.resolvedEditsExportDir.value,
            outputName: exportFileName.value.trim() || 'mixdown',
            range,
            targets: renderTargets.value,
        });
    }

    /** Stop the running export: finished files are kept */
    function stopExport() {
        send('editStopRender');
    }

    function fmtProjectDate(ts: number) {
        if (!ts) return '';
        try {
            return new Date(ts).toLocaleString();
        } catch {
            return '';
        }
    }

    const PROJECTS_VIEW_KEY = 'waxlab_edit_view_mode_v1';

    // Folders come from the backend with the project list (spec docs/specs/edit-project-folders.md)
    const projectFolders = ref<ProjectFolder[]>([]);

    const selectedFolderId = ref<string>('all');

    const projectsViewMode = ref<'grid' | 'list'>(localStorage.getItem(PROJECTS_VIEW_KEY) === 'list' ? 'list' : 'grid');

    function setProjectsViewMode(mode: 'grid' | 'list') {
        projectsViewMode.value = mode;
        try { localStorage.setItem(PROJECTS_VIEW_KEY, mode); } catch { /* best effort */ }
    }

    /** A folder was just asked for: select it when the list brings it */
    let selectNewFolder = false;
    /** The old localStorage folders were sent: the key goes once the backend answers */
    let legacySent = false;

    /** Send the folders an older version kept in localStorage, once */
    function importLegacyFolders() {
        let raw: string | null = null;
        try { raw = localStorage.getItem(LEGACY_FOLDERS_KEY); } catch { /* best effort */ }
        if (raw === null) return;
        const payload = legacyFoldersPayload(raw);
        if (payload) {
            legacySent = true;
            send('editFoldersImportLegacy', payload);
        } else {
            try { localStorage.removeItem(LEGACY_FOLDERS_KEY); } catch { /* best effort */ }
        }
    }

    /** The backend's project list, with its folders */
    function applyProjectsList(json: Extract<EditEvent, { action: 'editProjectsList' }>) {
        const before = projectFolders.value;
        projectsList.value = json.projects || [];
        projectFolders.value = json.folders || [];
        const added = selectNewFolder ? addedFolderId(before, projectFolders.value) : null;
        selectNewFolder = false;
        selectedFolderId.value = added ?? keptSelection(selectedFolderId.value, projectFolders.value);
        if (legacySent) {
            legacySent = false;
            try { localStorage.removeItem(LEGACY_FOLDERS_KEY); } catch { /* best effort */ }
        }
    }

    const filteredHubProjects = computed(() => projectsInFolder(projectsList.value, selectedFolderId.value));

    function getProjectFolderName(projectId: string): string {
        const fid = projectsList.value.find(p => p.id === projectId)?.folderId;
        if (!fid) return '';
        return projectFolders.value.find(f => f.id === fid)?.name || '';
    }

    function createProjectFolder() {
        $q.dialog({
            title: t('edit.newFolder'),
            color: 'primary',
            prompt: { model: '', type: 'text', color: 'primary' },
            cancel: { color: 'wl-1', flat: true },
        }).onOk((name: string) => {
            const clean = (name || '').trim();
            if (!clean) return;
            selectNewFolder = true;
            send('editFolderCreate', { name: clean });
        });
    }

    function renameProjectFolder(folder: ProjectFolder) {
        $q.dialog({
            title: t('edit.renameFolder'),
            color: 'primary',
            prompt: { model: folder.name, type: 'text', color: 'primary' },
            cancel: { color: 'wl-1', flat: true },
        }).onOk((name: string) => {
            const clean = (name || '').trim();
            if (!clean) return;
            send('editFolderRename', { id: folder.id, name: clean });
        });
    }

    function deleteProjectFolder(folder: ProjectFolder) {
        if (selectedFolderId.value === folder.id) selectedFolderId.value = 'all';
        send('editFolderDelete', { id: folder.id });
    }

    function moveProjectToFolder(projectId: string, folderId: string) {
        const target = folderId === 'none' || folderId === 'all' ? null : folderId;
        send('editProjectMoveToFolder', { projectId, folderId: target });
    }

    function clearEditAudioCaches() {
        rt.audioCacheEpoch += 1;
        bufferCache.clear();
        stretchCache.clear();
        d.stretchPromises.clear();
        d.decodePromises.clear();
        d.peakPromises.clear();
        d.peakFailures.clear();
        d.peaksCache.clear();
    }

    /** Free everything a loaded project holds (decoded audio, stretch copies, peaks, history,
     *  audio graph and context) so going back to the project list returns the memory. */

    function releaseEditorResources() {
        d.stopPlayback();
        clearEditAudioCaches();
        d.requestWebviewGc(500);
        if (rt.pruneTimer) {
            window.clearTimeout(rt.pruneTimer);
            rt.pruneTimer = undefined;
        }
        undoStack.value = [];
        redoStack.value = [];
        rt.reverbIr = undefined;
        trackMixNodes.clear();
        if (rt.audioCtx) {
            const old = rt.audioCtx;
            rt.audioCtx = undefined;
            old.close().catch(() => {});
        }
    }

    function closeProjectToHub() {
        if (currentProjectId.value) {
            saveCurrentProject();
        }
        releaseEditorResources();
        $1t.editProjectId.value = undefined;
        currentProjectId.value = undefined;
        currentProjectName.value = '';
        clips.value = [];
        selectedClipIds.value = [];
        rangeSelection.value = undefined;
        importLegacyFolders();
        $1t.send('editListProjects');
    }

    function openProjectsDialog() {
        closeProjectToHub();
    }

    function createProject() {
        const name = newProjectName.value.trim();
        if (!name) return;
        rt.pendingCreateFolderId = (selectedFolderId.value !== 'all' && selectedFolderId.value !== 'none')
            ? selectedFolderId.value
            : null;
        $1t.send('editCreateProject', {
            name,
            copyAudio: true,
        });
    }

    function openProjectById(id: string) {
        $1t.send('editLoadProject', { id });
    }

    function renameProject(proj: EditProjectSummary) {
        $q.dialog({
            title: t('edit.renameProject'),
            color: 'primary',
            prompt: { model: proj.name, type: 'text', color: 'primary' },
            cancel: { color: 'wl-1', flat: true },
        }).onOk((name: string) => {
            const clean = (name || '').trim();
            if (!clean || clean === proj.name) return;
            $1t.send('editRenameProject', { id: proj.id, name: clean });
            if (currentProjectId.value === proj.id) {
                currentProjectName.value = clean;
            }
        });
    }

    function deleteProject(proj: EditProjectSummary) {
        $q.dialog({
            title: t('edit.deleteProject'),
            message: t('edit.deleteProjectConfirm', { name: proj.name }),
            cancel: { color: 'wl-1', flat: true },
            ok: { label: t('edit.deleteProject'), color: 'red-4', flat: true },
        }).onOk(() => {
            $1t.send('editDeleteProject', { id: proj.id });
            if (currentProjectId.value === proj.id) {
                d.stopPlayback();
                $1t.editProjectId.value = undefined;
                currentProjectId.value = undefined;
                currentProjectName.value = '';
                clips.value = [];
                selectedClipIds.value = [];
                rangeSelection.value = undefined;
                d.draw();
            }
        });
    }

    function saveCurrentProject() {
        if (!currentProjectId.value) return;
        savingProject.value = true;
        $1t.send('editSaveProject', {
            project: {
                id: currentProjectId.value,
                name: currentProjectName.value,
                copyAudio: currentProjectCopyAudio.value,
                createdAt: rt.currentProjectCreatedAt,
                updatedAt: Date.now(),
                bpm: bpm.value,
                gridDiv: gridDiv.value,
                snapToGrid: snapToGrid.value,
                loopEnabled: loop.value,
                tracks: tracks.value,
                clips: clips.value,
            },
        });
    }

    function scheduleAutoSave() {
        if (rt.suppressAutoSave || !currentProjectId.value) return;
        if (rt.autoSaveTimer) window.clearTimeout(rt.autoSaveTimer);
        rt.autoSaveTimer = window.setTimeout(() => {
            saveCurrentProject();
        }, 900);
    }

    function importAudioForProject(path: string): Promise<string> {
        const projectId = currentProjectId.value;
        if (!projectId) return Promise.resolve(path);
        return new Promise((resolve) => {
            const list = importWaiters.get(path) ?? [];
            list.push(resolve);
            importWaiters.set(path, list);
            $1t.send('editImportAudio', {
                projectId,
                path,
                copyAudio: true,
            });
        });
    }

    function saveEditViewState() {
        if (!currentProjectId.value) return;
        $1t.editViewStates[currentProjectId.value] = {
            activeTrackId: activeTrackId.value,
            selectedClipIds: [...selectedClipIds.value],
            rangeSelection: rangeSelection.value ? { ...rangeSelection.value } : undefined,
            playheadSec: playheadSec.value,
            markerSec: markerSec.value,
            viewStart: viewStart.value,
            viewEnd: viewEnd.value,
            scrollY: scrollY.value,
            showFx: showFx.value,
            metronome: metronome.value,
            undoStack: undoStack.value.slice(),
            redoStack: redoStack.value.slice(),
        };
    }

    async function applyLoadedProject(proj: any) {
        if (currentProjectId.value && currentProjectId.value !== proj.id) {
            saveEditViewState();
        }
        const switchingProject = !!currentProjectId.value && currentProjectId.value !== proj.id;
        d.stopPlayback();
        rt.suppressAutoSave = true;
        $1t.editProjectId.value = proj.id;
        currentProjectId.value = proj.id;
        currentProjectName.value = proj.name || 'Untitled Project';
        currentProjectCopyAudio.value = proj.copyAudio ?? true;
        rt.currentProjectCreatedAt = proj.createdAt || Date.now();
        bpm.value = Number(proj.bpm) || 120;
        gridDiv.value = Number(proj.gridDiv) || 1;
        snapToGrid.value = proj.snapToGrid ?? true;
        loop.value = proj.loopEnabled ?? false;
        tracks.value = Array.isArray(proj.tracks) && proj.tracks.length > 0
            ? proj.tracks
            : [{ id: uid('tr'), name: 'Audio 1', color: TRACK_COLORS[0], muted: false, solo: false, volumeDb: 0, pan: 0 }];
        const seenClipIds = new Set<string>();
        clips.value = Array.isArray(proj.clips)
            ? proj.clips.map((c: any) => {
                let id = String(c.id || uid('clip'));
                if (seenClipIds.has(id)) id = uid('clip');
                seenClipIds.add(id);
                return { ...defaultClipFx(), ...c, id };
            })
            : [];

        if (switchingProject) {
            clearEditAudioCaches();
        }
        const saved = $1t.editViewStates[proj.id];
        if (saved) {
            activeTrackId.value = tracks.value.some(t => t.id === saved.activeTrackId)
                ? saved.activeTrackId
                : tracks.value[0].id;
            selectedClipIds.value = Array.isArray(saved.selectedClipIds)
                ? saved.selectedClipIds.filter((id: string) => seenClipIds.has(id))
                : [];
            rangeSelection.value = saved.rangeSelection && tracks.value.some(t => t.id === saved.rangeSelection.trackId)
                ? { ...saved.rangeSelection }
                : undefined;
            playheadSec.value = typeof saved.playheadSec === 'number' ? saved.playheadSec : 0;
            markerSec.value = typeof saved.markerSec === 'number' ? saved.markerSec : 0;
            showFx.value = typeof saved.showFx === 'boolean' ? saved.showFx : true;
            metronome.value = typeof saved.metronome === 'boolean' ? saved.metronome : false;
            undoStack.value = Array.isArray(saved.undoStack) ? saved.undoStack : [];
            redoStack.value = Array.isArray(saved.redoStack) ? saved.redoStack : [];
        } else {
            activeTrackId.value = tracks.value[0].id;
            selectedClipIds.value = [];
            rangeSelection.value = undefined;
            playheadSec.value = 0;
            markerSec.value = 0;
            undoStack.value = [];
            redoStack.value = [];
        }
        rt.playFromPlayheadOnce = false;

        const uniquePaths = Array.from(new Set(clips.value.map(c => c.path)));
        if (uniquePaths.length > 0) {
            // Only waveform peaks are loaded up front; PCM is decoded on demand (see
            // enforceEditAudioBudget), starting with what plays right at the playhead.
            decodingCount.value += uniquePaths.length;
            const queue = uniquePaths.slice();
            const openedId = proj.id;
            const worker = async () => {
                while (queue.length > 0) {
                    const p = queue.shift()!;
                    try {
                        if (currentProjectId.value === openedId) await d.loadPeaks(p);
                    } catch { /* best effort */ }
                    decodingCount.value = Math.max(0, decodingCount.value - 1);
                }
            };
            await Promise.all(Array.from({ length: Math.min(d.PEAK_CONCURRENCY, queue.length) }, worker));
            if (currentProjectId.value === openedId) {
                const ph = playheadSec.value;
                for (const c of clips.value) {
                    if (d.clipOverlaps(c, ph, ph + d.PLAY_PREP_AHEAD_SEC)) d.ensureClipAudio(c);
                }
            }
        }
        rt.suppressAutoSave = false;
        if (saved && typeof saved.viewStart === 'number' && typeof saved.viewEnd === 'number' && saved.viewEnd > saved.viewStart) {
            viewStart.value = saved.viewStart;
            viewEnd.value = saved.viewEnd;
            d.setScrollY(typeof saved.scrollY === 'number' ? saved.scrollY : 0);
            d.draw();
        } else {
            d.zoomFit();
        }
        importLegacyFolders();
        $1t.send('editListProjects');

        for (const c of clips.value) {
            if (!c.origCamelot && c.path) {
                $1t.send('editAnalyzeKey', { path: c.path, clipId: c.id });
            }
        }

        if (rt.pendingQuickTagPath) {
            const p = rt.pendingQuickTagPath;
            rt.pendingQuickTagPath = undefined;
            await d.addClipFromPath(activeTrackId.value, p, markerSec.value);
        }
    }

    return {
        exportMixdown, stopExport, fmtProjectDate, PROJECTS_VIEW_KEY, projectFolders,
        selectedFolderId, projectsViewMode, setProjectsViewMode, importLegacyFolders,
        applyProjectsList, filteredHubProjects, getProjectFolderName, createProjectFolder,
        renameProjectFolder, deleteProjectFolder, moveProjectToFolder, clearEditAudioCaches,
        releaseEditorResources, closeProjectToHub, openProjectsDialog, createProject, openProjectById,
        renameProject, deleteProject, saveCurrentProject, scheduleAutoSave, importAudioForProject,
        saveEditViewState, applyLoadedProject,
    };
}
export type EditProjects = ReturnType<typeof createEditProjects>;
