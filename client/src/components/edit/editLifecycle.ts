// Editor lifecycle: autosave and cache watches, mount (events, listeners, project restore) and unmount.
import { onMounted, onUnmounted, watch } from 'vue';
import { useServerEvents } from '../../scripts/events';
import type { EventOf, EventsWithPrefix } from '../../scripts/protocol';
import { renderProgress } from '../../stores/editExport';
import { translateError, backendError } from '../../scripts/i18n';
import { notify } from '../../scripts/notify';
import { fetchStemModels, onStemsDone, onStemsError } from '../../scripts/stems';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditLifecycle(d: EditState & EditorLinks) {
    /** The end of a mixdown: the files written, or why it stopped (finished files are kept) */
    function onMixdownDone(json: EventOf<'editMixdownDone'>) {
        exporting.value = false;
        const kept = json.files.length ? ' ' + t('edit.exp.filesKept', { count: json.files.length }) : '';
        if (json.status === 'ok') {
            d.exportDialog.value = false;
            const more = json.files.length > 1 ? ' ' + t('edit.exp.filesWritten', { count: json.files.length }) : '';
            notify(t('edit.mixdownExported', { path: json.outputPath }) + more, { tone: 'success', timeout: 4500 });
            if ($1t.settings.value.path) $1t.loadQuickTag();
        } else if (json.status === 'cancelled') {
            notify(t('edit.exp.stopped') + kept, { tone: 'warning', timeout: 4500 });
        } else {
            notify(t('edit.exportFailed', { error: backendError(json) }) + kept, { tone: 'error', timeout: 6000 });
        }
    }

    const {
        tracks, clips, activeTrackId, pickingFile, exporting, loop, markerSec, bpm, snapToGrid, gridDiv,
        currentProjectId, savingProject, importWaiters, editStemsJobId, $1t, t, rt,
    } = d;

    watch([tracks, clips, bpm, gridDiv, snapToGrid, loop, d.exportFileName, d.exportTags], () => {
        d.scheduleAutoSave();
    }, { deep: true });

    watch(() => clips.value.map(c => d.stretchKeyFor(c) ?? c.path).join('\n'), () => {
        d.schedulePruneEditAudioCaches();
    });

    watch([bpm, gridDiv], () => {
        if (Number(bpm.value) > 0) d.draw();
    });

    watch(() => $1t.editPath.value, (p) => {
        if (p) {
            if (currentProjectId.value) {
                d.addClipFromPath(activeTrackId.value, p, markerSec.value);
            } else {
                rt.pendingQuickTagPath = p;
            }
            $1t.editPath.value = undefined;
        }
    });

    onMounted(() => {
        const onEditEvent = (json: EventsWithPrefix<'edit'>) => {
            if (json.action === 'editProjectsList') {
                d.applyProjectsList(json);
            } else if (json.action === 'editProjectLoaded' && json.project) {
                // A project created inside a folder goes into it
                if (rt.pendingCreateFolderId && json.project.id) {
                    d.moveProjectToFolder(json.project.id, rt.pendingCreateFolderId);
                    rt.pendingCreateFolderId = null;
                }
                d.applyLoadedProject(json.project);
            } else if (json.action === 'editProjectSaved') {
                savingProject.value = false;
            } else if (json.action === 'editAudioImported') {
                const orig = json.originalPath;
                const finalPath = json.path || orig;
                const waiters = importWaiters.get(orig);
                if (waiters && waiters.length > 0) {
                    const fn = waiters.shift()!;
                    if (waiters.length === 0) importWaiters.delete(orig);
                    fn(finalPath);
                }
            } else if (json.action === 'editFilePicked') {
                pickingFile.value = false;
                if (json.path) {
                    d.addClipFromPath(rt.pendingPickTrackId, json.path);
                }
            } else if (json.action === 'editKeyAnalyzed') {
                if (json.error && !json.camelot) {
                    notify(t('edit.keyAnalysisFailed', { error: translateError(json.error) }), { tone: 'warning', timeout: 3000 });
                }
                for (const c of clips.value) {
                    if (c.id === json.clipId || (!c.origCamelot && clips.value.find(x => x.id === json.clipId)?.path === c.path)) {
                        c.origCamelot = json.camelot || '-';
                        c.origKey = json.standardKey || undefined;
                    }
                }
            } else if (json.action === 'editRenderProgress') {
                renderProgress.value = json.progress;
            } else if (json.action === 'editMixdownDone') {
                onMixdownDone(json);
            } else if (json.action === 'editJoinDone') {
                d.onJoinDone(json);
            }
        };
        useServerEvents('edit', onEditEvent);

        window.addEventListener('keydown', d.onKeyDown, true);
        window.addEventListener('keyup', d.onEditKeyUp, true);
        window.addEventListener('blur', d.onEditWindowBlur);
        window.addEventListener('resize', d.draw);

        d.importLegacyFolders();
        fetchStemModels();
        rt.offEditStemsListeners = [
            onStemsDone((job, stems) => {
                if (job.context !== 'edit') return;
                if (job.jobId === editStemsJobId.value) editStemsJobId.value = null;
                d.applyEditStems(job.clipId, stems);
            }),
            onStemsError((job, error, cancelled) => {
                if (!job || job.context !== 'edit') return;
                if (job.jobId === editStemsJobId.value) editStemsJobId.value = null;
                if (cancelled) notify(t('stems.cancelled'), { tone: 'muted' });
                else notify(t('stems.error', { error }), { tone: 'error' });
            }),
        ];
        $1t.send('editListProjects');
        if ($1t.editPath.value) {
            rt.pendingQuickTagPath = $1t.editPath.value;
            $1t.editPath.value = undefined;
        }
        if ($1t.editProjectId.value) {
            $1t.send('editLoadProject', { id: $1t.editProjectId.value });
        }
        d.draw();
    });

    onUnmounted(() => {
        d.unregisterEditAudioReset();
        // The global socket handler would otherwise keep this whole component scope alive
        d.cancelScheduledDraw();
        if (rt.pruneTimer) {
            window.clearTimeout(rt.pruneTimer);
            rt.pruneTimer = undefined;
        }
        if (rt.tapPulseTimer) {
            window.clearTimeout(rt.tapPulseTimer);
            rt.tapPulseTimer = undefined;
        }
        rt.cancelClockWatch?.();
        rt.cancelClockWatch = null;
        rt.offEditStemsListeners.forEach(off => off());
        rt.offEditStemsListeners = [];
        rt.leftResizeCleanup?.();
        rt.externalDragCleanup?.();
        rt.canvasResizeObserver?.disconnect();
        rt.canvasResizeObserver = null;
        d.saveEditViewState();
        window.removeEventListener('mousemove', d.onCanvasMouseMove);
        window.removeEventListener('mouseup', d.onCanvasMouseUp);
        d.stopAutoScroll();
        if (rt.autoSaveTimer) {
            window.clearTimeout(rt.autoSaveTimer);
            rt.autoSaveTimer = undefined;
            d.saveCurrentProject();
        }
        d.stopPlayback();
        d.clearEditAudioCaches();
        rt.reverbIr = undefined;
        if (rt.audioCtx) {
            rt.audioCtx.close().catch(() => {});
            rt.audioCtx = undefined;
        }
        window.removeEventListener('keydown', d.onKeyDown, true);
        window.removeEventListener('keyup', d.onEditKeyUp, true);
        window.removeEventListener('blur', d.onEditWindowBlur);
        window.removeEventListener('resize', d.draw);
    });
}
