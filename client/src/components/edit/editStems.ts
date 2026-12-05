// Stem separation of the selected clip, and placing the stems on new tracks.
import { translateError } from '../../scripts/i18n';
import { stemMeta, startStemsSeparation, cancelStemsJob, type StemFile } from '../../scripts/stems';
import { DawClip, DawTrack, uid } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditStems(d: EditState & EditorLinks) {
    const {
        tracks, clips, pushHistory, decodingCount, currentProjectId, currentProjectCopyAudio,
        editStemsJobId, canRunEditStems, selectedClip, t, $q,
    } = d;

    function startEditStems(modelId: string) {
        if (!canRunEditStems.value || !selectedClip.value) return;
        editStemsJobId.value = startStemsSeparation({
            path: selectedClip.value.path,
            modelId,
            context: 'edit',
            clipId: selectedClip.value.id,
        });
    }

    function cancelEditStems() {
        if (editStemsJobId.value) cancelStemsJob(editStemsJobId.value);
    }

    async function applyEditStems(clipId: string | undefined, stems: StemFile[]) {
        const src = clips.value.find(c => c.id === clipId);
        if (!src || stems.length === 0) return;
        const srcTrackIdx = tracks.value.findIndex(tr => tr.id === src.trackId);

        decodingCount.value += 1;
        try {
            const prepared: Array<{ stem: StemFile; resolvedPath: string; buf: AudioBuffer }> = [];
            for (const stem of stems) {
                const resolvedPath = currentProjectId.value && currentProjectCopyAudio.value
                    ? await d.importAudioForProject(stem.path)
                    : stem.path;
                const buf = await d.decodePath(resolvedPath);
                prepared.push({ stem, resolvedPath, buf });
            }

            pushHistory();
            if (srcTrackIdx >= 0) {
                tracks.value[srcTrackIdx].muted = true;
            }
            const baseName = src.name.replace(/\.[^/.]+$/, '');
            let insertAt = srcTrackIdx >= 0 ? srcTrackIdx + 1 : tracks.value.length;

            for (const item of prepared) {
                const meta = stemMeta(item.stem.name);
                const tr: DawTrack = {
                    id: uid('tr'),
                    name: `${baseName} · ${meta.label}`,
                    color: meta.color,
                    muted: false,
                    solo: false,
                    volumeDb: 0,
                    pan: 0,
                };
                tracks.value.splice(insertAt, 0, tr);
                insertAt += 1;

                const dur = item.buf.duration;
                const trimStart = Math.min(src.trimStart, Math.max(0, dur - 0.05));
                const trimEnd = Math.max(trimStart + 0.05, Math.min(src.trimEnd, dur));
                const stemClip: DawClip = {
                    ...src,
                    id: uid('clip'),
                    trackId: tr.id,
                    path: item.resolvedPath,
                    name: `${baseName} [${meta.label}]`,
                    duration: dur,
                    trimStart,
                    trimEnd,
                    color: meta.color,
                };
                clips.value.push(stemClip);
            }

            d.draw();
            d.restartIfPlaying();
            d.scheduleAutoSave();
            $q.notify({ message: t('stems.editDone'), color: 'positive', textColor: 'black', position: 'top-right', timeout: 2500 });
        } catch (e: any) {
            $q.notify({ message: t('stems.loadFailed', { error: translateError(e?.message || e) }), color: 'negative', position: 'top-right' });
        } finally {
            decodingCount.value = Math.max(0, decodingCount.value - 1);
        }
    }

    return {
        startEditStems, cancelEditStems, applyEditStems,
    };
}
export type EditStems = ReturnType<typeof createEditStems>;
