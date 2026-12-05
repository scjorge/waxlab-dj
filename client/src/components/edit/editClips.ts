// Clip and track editing: add / remove tracks, add clips, split, copy / cut / paste, delete,
// duplicate, mute / solo, rename, colours, per-clip effects, tempo and key.
import { translateError } from '../../scripts/i18n';
import { semitonesBetweenCamelot, transposeCamelot } from '../../scripts/camelot';
import { detectBpmFromBuffer } from '../../scripts/bpm';
import { RULER_H, TRACK_H, TRACK_COLORS, DawClip, defaultClipFx, clipTempoRatio, clipTimelineDuration, DawTrack, uid, ClipFxKey, transposeKeyStr } from '../../logic/editModel';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

export function createEditClips(d: EditState & EditorLinks) {
    const {
        tracks, clips, activeTrackId, selectedClipIds, selectedClipId, rangeSelection, clipboardClips,
        pushHistory, decodingCount, pickingFile, markerSec, bpm, tapPulse, snapToGrid, gridDiv, 
        currentProjectId, viewEnd, canvasWrap, scrollY, selectedClip, clipModel, arrangementEndSec,
        hasRange, canSplit, $1t, t, $q, rt,
    } = d;

    function tapBpm(e: PointerEvent) {
        if (e.pointerType === 'mouse' && e.button !== 0) return;
        tapPulse.value = true;
        if (rt.tapPulseTimer) window.clearTimeout(rt.tapPulseTimer);
        rt.tapPulseTimer = window.setTimeout(() => {
            tapPulse.value = false;
        }, 140);

        const now = performance.now();
        if (rt.tapTimes.length > 0 && now - rt.tapTimes[rt.tapTimes.length - 1] > 2000) {
            rt.tapTimes = [];
        }
        rt.tapTimes.push(now);
        if (rt.tapTimes.length > 8) rt.tapTimes.shift();

        if (rt.tapTimes.length >= 2) {
            const avgMs = (rt.tapTimes[rt.tapTimes.length - 1] - rt.tapTimes[0]) / (rt.tapTimes.length - 1);
            const nextBpm = Math.max(20, Math.min(300, Math.round(60000 / avgMs)));
            bpm.value = nextBpm;
        }
    }

    function addTrack() {
        pushHistory();
        const idx = tracks.value.length;
        const tr: DawTrack = {
            id: uid('tr'),
            name: `Audio ${idx + 1}`,
            color: TRACK_COLORS[idx % TRACK_COLORS.length],
            muted: false,
            solo: false,
            volumeDb: 0,
            pan: 0,
        };
        tracks.value.push(tr);
        activeTrackId.value = tr.id;
        setTimeout(() => {
            const viewH = Math.max(1, (canvasWrap.value?.clientHeight ?? 400) - RULER_H);
            const needed = tracks.value.length * TRACK_H - viewH;
            if (needed > scrollY.value) d.setScrollY(needed);
            else d.draw();
        }, 0);
    }

    function removeTrack(idx: number) {
        if (tracks.value.length <= 1) return;
        pushHistory();
        const removed = tracks.value.splice(idx, 1)[0];
        clips.value = clips.value.filter(c => c.trackId !== removed.id);
        if (activeTrackId.value === removed.id) {
            activeTrackId.value = tracks.value[0].id;
        }
        d.setScrollY(scrollY.value);
    }

    function pickFileForTrack(trackId: string) {
        if (pickingFile.value) return;
        pickingFile.value = true;
        rt.pendingPickTrackId = trackId;
        activeTrackId.value = trackId;
        $1t.send('editPickFile');
    }

    
    function transposedKeyLabel(c: DawClip): string {
        return transposeKeyStr(c.origCamelot, c.origKey, c.pitchSemitones || 0);
    }

    function clipCurrentCamelot(c: DawClip): string {
        const base = c.origCamelot || c.origKey;
        if (!base) return '';
        return transposeCamelot(base, c.pitchSemitones || 0);
    }

    function selectClipCamelotKey(c: DawClip, k: string) {
        pushHistory();
        if (c.origCamelot) {
            c.pitchSemitones = semitonesBetweenCamelot(c.origCamelot, k);
        } else {
            c.origCamelot = k;
            c.pitchSemitones = 0;
        }
        d.draw();
        d.restartIfPlaying();
    }

    function shiftClipPitch(c: DawClip, delta: number) {
        pushHistory();
        c.pitchSemitones = Math.max(-12, Math.min(12, (c.pitchSemitones || 0) + delta));
        d.draw();
        d.restartIfPlaying();
    }

    function resetClipPitch(c: DawClip) {
        pushHistory();
        c.pitchSemitones = 0;
        d.draw();
        d.restartIfPlaying();
    }

    async function addClipFromPath(trackId: string, path: string, atSec?: number) {
        decodingCount.value += 1;
        try {
            const resolvedPath = currentProjectId.value ? await d.importAudioForProject(path) : path;
            const buf = await d.decodePath(resolvedPath);
            const detectedBpm = detectBpmFromBuffer(buf);
            if (clips.value.length === 0) {
                bpm.value = detectedBpm;
            }
            const startAt = atSec ?? Math.max(0, markerSec.value);

            const clip: DawClip = {
                id: uid('clip'),
                trackId,
                path: resolvedPath,
                name: resolvedPath.split(/[\\/]/).pop() ?? 'Clip',
                duration: buf.duration,
                timelineStart: Number(startAt.toFixed(3)),
                trimStart: 0,
                trimEnd: Number(buf.duration.toFixed(3)),
                fadeIn: 0,
                fadeOut: 0,
                gainDb: 0,
                ...defaultClipFx(detectedBpm),
            };
            pushHistory();
            clips.value.push(clip);
            selectedClipId.value = clip.id;
            $1t.send('editAnalyzeKey', { path: resolvedPath, clipId: clip.id });
            if (arrangementEndSec.value > viewEnd.value) {
                d.zoomFit();
            } else {
                d.draw();
            }
        } catch (e: any) {
            $q.notify({ message: t('edit.loadClipFailed', { error: translateError(e?.message || e) }), color: 'negative', position: 'top-right' });
        } finally {
            decodingCount.value = Math.max(0, decodingCount.value - 1);
        }
    }

    function bringClipToFront(id: string) {
        const idx = clips.value.findIndex(c => c.id === id);
        if (idx !== -1 && idx < clips.value.length - 1) {
            const [item] = clips.value.splice(idx, 1);
            clips.value.push(item);
        }
    }

    function clampSelectedClip() {
        const c = selectedClip.value;
        if (!c) return;
        c.timelineStart = Math.max(0, Number(c.timelineStart) || 0);
        c.trimStart = Math.max(0, Math.min(Number(c.trimStart) || 0, c.duration - 0.05));
        c.trimEnd = Math.max(c.trimStart + 0.05, Math.min(Number(c.trimEnd) || c.duration, c.duration));
        const finalLen = clipTimelineDuration(c);
        c.fadeIn = Math.max(0, Math.min(Number(c.fadeIn) || 0, finalLen));
        c.fadeOut = Math.max(0, Math.min(Number(c.fadeOut) || 0, finalLen));
    }

    function splitAtTimeOnTrack(trackId: string, splitSec: number) {
        const newClips: DawClip[] = [];
        for (const c of clips.value) {
            if (c.trackId !== trackId) continue;
            const ratio = clipTempoRatio(c);
            const len = clipTimelineDuration(c);
            const cEnd = c.timelineStart + len;
            if (splitSec > c.timelineStart + 0.02 && splitSec < cEnd - 0.02) {
                const offset = (splitSec - c.timelineStart) * ratio;
                const cutPoint = c.trimStart + offset;
                const right: DawClip = {
                    ...c,
                    id: uid('clip'),
                    timelineStart: Number(splitSec.toFixed(3)),
                    trimStart: Number(cutPoint.toFixed(3)),
                    fadeIn: 0,
                };
                c.trimEnd = Number(cutPoint.toFixed(3));
                c.fadeOut = Math.min(c.fadeOut, clipTimelineDuration(c));
                newClips.push(right);
            }
        }
        if (newClips.length > 0) clips.value.push(...newClips);
    }

    function splitAtPlayheadOrSelection() {
        if (hasRange.value && rangeSelection.value) {
            pushHistory();
            splitAtTimeOnTrack(rangeSelection.value.trackId, rangeSelection.value.startSec);
            splitAtTimeOnTrack(rangeSelection.value.trackId, rangeSelection.value.endSec);
            d.draw();
            return;
        }
        const c = selectedClip.value;
        if (!c || !canSplit.value) return;
        pushHistory();
        splitAtTimeOnTrack(c.trackId, markerSec.value);
        d.draw();
    }

    function copySelection() {
        if (hasRange.value && rangeSelection.value) {
            const { trackId, startSec, endSec } = rangeSelection.value;
            const copied: Omit<DawClip, 'id' | 'trackId'>[] = [];
            for (const c of clips.value) {
                if (c.trackId !== trackId) continue;
                const ratio = clipTempoRatio(c);
                const cStart = c.timelineStart;
                const cEnd = c.timelineStart + clipTimelineDuration(c);
                const ovStart = Math.max(startSec, cStart);
                const ovEnd = Math.min(endSec, cEnd);
                if (ovEnd - ovStart > 0.02) {
                    const trimOffset = (ovStart - cStart) * ratio;
                    const srcDur = (ovEnd - ovStart) * ratio;
                    const dur = ovEnd - ovStart;
                    copied.push({
                        path: c.path,
                        name: c.name,
                        duration: c.duration,
                        timelineStart: Number((ovStart - startSec).toFixed(3)),
                        trimStart: Number((c.trimStart + trimOffset).toFixed(3)),
                        trimEnd: Number((c.trimStart + trimOffset + srcDur).toFixed(3)),
                        fadeIn: ovStart === cStart ? Math.min(c.fadeIn, dur) : 0,
                        fadeOut: ovEnd === cEnd ? Math.min(c.fadeOut, dur) : 0,
                        gainDb: c.gainDb,
                        normalize: c.normalize,
                        comp: c.comp,
                        hpfHz: c.hpfHz,
                        lpfHz: c.lpfHz,
                        eqLowDb: c.eqLowDb,
                        eqMidDb: c.eqMidDb,
                        eqHighDb: c.eqHighDb,
                        delayMix: c.delayMix,
                        delayMs: c.delayMs,
                        reverbMix: c.reverbMix,
                        origBpm: c.origBpm,
                        clipBpm: c.clipBpm,
                        preservePitch: c.preservePitch,
                        origCamelot: c.origCamelot,
                        origKey: c.origKey,
                        pitchSemitones: c.pitchSemitones || 0,
                    });
                }
            }
            if (copied.length > 0) {
                clipboardClips.value = copied;
                $q.notify({ message: t('edit.selectionCopied'), color: 'primary', textColor: 'black', position: 'top-right', timeout: 1200 });
            }
            return;
        }
        const selClips = clips.value.filter(c => selectedClipIds.value.includes(c.id));
        if (selClips.length === 0) return;
        const minStart = Math.min(...selClips.map(c => c.timelineStart));
        const trackIndices = selClips.map(c => Math.max(0, tracks.value.findIndex(t => t.id === c.trackId)));
        const minTrackIdx = Math.min(...trackIndices);
        clipboardClips.value = selClips.map(c => {
            const ti = Math.max(0, tracks.value.findIndex(t => t.id === c.trackId));
            return {
                path: c.path,
                name: c.name,
                duration: c.duration,
                timelineStart: Number((c.timelineStart - minStart).toFixed(3)),
                trimStart: c.trimStart,
                trimEnd: c.trimEnd,
                fadeIn: c.fadeIn,
                fadeOut: c.fadeOut,
                gainDb: c.gainDb,
                normalize: c.normalize,
                comp: c.comp,
                hpfHz: c.hpfHz,
                lpfHz: c.lpfHz,
                eqLowDb: c.eqLowDb,
                eqMidDb: c.eqMidDb,
                eqHighDb: c.eqHighDb,
                delayMix: c.delayMix,
                delayMs: c.delayMs,
                reverbMix: c.reverbMix,
                origBpm: c.origBpm,
                clipBpm: c.clipBpm,
                preservePitch: c.preservePitch,
                origCamelot: c.origCamelot,
                origKey: c.origKey,
                pitchSemitones: c.pitchSemitones || 0,
                trackOffset: ti - minTrackIdx,
            };
        });
        $q.notify({ message: selClips.length > 1 ? t('edit.clipsCopied', { count: selClips.length }) : t('edit.clipCopied'), color: 'primary', textColor: 'black', position: 'top-right', timeout: 1200 });
    }

    function cutSelection() {
        copySelection();
        deleteSelectionOrClip();
    }

    function pasteClipboard() {
        if (clipboardClips.value.length === 0) return;
        pushHistory();
        const baseTrackIdx = Math.max(0, tracks.value.findIndex(t => t.id === activeTrackId.value));
        const pasteAt = markerSec.value;
        const newIds: string[] = [];
        for (const item of clipboardClips.value) {
            const { trackOffset, ...rest } = item;
            const targetIdx = Math.min(tracks.value.length - 1, baseTrackIdx + (trackOffset ?? 0));
            const targetTrack = tracks.value[targetIdx]?.id ?? activeTrackId.value;
            const nc: DawClip = {
                ...rest,
                id: uid('clip'),
                trackId: targetTrack,
                timelineStart: Number((pasteAt + item.timelineStart).toFixed(3)),
            };
            clips.value.push(nc);
            newIds.push(nc.id);
        }
        if (newIds.length > 0) selectedClipIds.value = newIds;
        if (arrangementEndSec.value > viewEnd.value) d.zoomFit();
        else d.draw();
        d.restartIfPlaying();
    }

    function deleteSelectionOrClip() {
        if (hasRange.value && rangeSelection.value) {
            pushHistory();
            const { trackId, startSec, endSec } = rangeSelection.value;
            splitAtTimeOnTrack(trackId, startSec);
            splitAtTimeOnTrack(trackId, endSec);
            clips.value = clips.value.filter(c => {
                if (c.trackId !== trackId) return true;
                const cEnd = c.timelineStart + clipTimelineDuration(c);
                return cEnd <= startSec + 0.01 || c.timelineStart >= endSec - 0.01;
            });
            rangeSelection.value = undefined;
            selectedClipIds.value = [];
            d.draw();
            return;
        }
        if (selectedClipIds.value.length === 0) return;
        pushHistory();
        const delSet = new Set(selectedClipIds.value);
        clips.value = clips.value.filter(c => !delSet.has(c.id));
        selectedClipIds.value = [];
        d.draw();
    }

    function duplicateSelectedClip() {
        const selClips = clips.value.filter(c => selectedClipIds.value.includes(c.id));
        if (selClips.length === 0) return;
        pushHistory();
        const minStart = Math.min(...selClips.map(c => c.timelineStart));
        const maxEnd = Math.max(...selClips.map(c => c.timelineStart + clipTimelineDuration(c)));
        const span = maxEnd - minStart;
        const newIds: string[] = [];
        for (const c of selClips) {
            const dup: DawClip = {
                ...c,
                id: uid('clip'),
                timelineStart: Number((c.timelineStart + span).toFixed(3)),
            };
            clips.value.push(dup);
            newIds.push(dup.id);
        }
        selectedClipIds.value = newIds;
        if (maxEnd + span > viewEnd.value) d.zoomFit();
        else d.draw();
    }

    function snap(sec: number): number {
        if (!snapToGrid.value || !bpm.value || bpm.value <= 0) return sec;
        const step = (60 / bpm.value) * gridDiv.value;
        return Math.round(sec / step) * step;
    }

    function isTrackAudible(tr: DawTrack): boolean {
        const hasSolo = tracks.value.some(t => t.solo);
        if (hasSolo) return tr.solo && !tr.muted;
        return !tr.muted;
    }

    function toggleMute(tr: DawTrack) {
        tr.muted = !tr.muted;
        d.updateLiveTrackMix();
        d.draw();
    }

    function toggleSolo(tr: DawTrack) {
        tr.solo = !tr.solo;
        d.updateLiveTrackMix();
        d.draw();
    }

    function renameTrack(tr: DawTrack) {
        $q.dialog({
            title: t('edit.trackNameTitle'),
            color: 'primary',
            prompt: { model: tr.name, type: 'text', color: 'primary' },
            cancel: { color: 'grey-4', flat: true },
        }).onOk((name: string) => {
            const clean = (name || '').trim();
            if (!clean || clean === tr.name) return;
            pushHistory();
            tr.name = clean;
            d.draw();
        });
    }

    function renameClip(c: DawClip) {
        $q.dialog({
            title: t('edit.renameClip'),
            color: 'primary',
            prompt: { model: c.name, type: 'text', color: 'primary' },
            cancel: { color: 'grey-4', flat: true },
        }).onOk((name: string) => {
            const clean = (name || '').trim();
            if (!clean || clean === c.name) return;
            pushHistory();
            c.name = clean;
            d.draw();
            d.scheduleAutoSave();
        });
    }

    function getTrackVerticalColor(tr: DawTrack): string {
        let first: DawClip | undefined;
        for (const c of clips.value) {
            if (c.trackId !== tr.id) continue;
            if (!first || c.timelineStart < first.timelineStart) first = c;
        }
        return first?.color || tr.color;
    }

    function setSelectedClipColor(color: string | undefined) {
        if (!selectedClip.value) return;
        pushHistory();
        selectedClip.value.color = color;
        d.draw();
    }

    function hasClipFx(c: DawClip): boolean {
        return c.normalize || c.comp || c.hpfHz > 25 || c.lpfHz < 19500
            || Math.abs(c.eqLowDb) > 0.1 || Math.abs(c.eqMidDb) > 0.1 || Math.abs(c.eqHighDb) > 0.1
            || c.delayMix > 0.02 || c.reverbMix > 0.02;
    }

    function resetClipFxField(key: ClipFxKey, value: number) {
        if (!selectedClip.value) return;
        (clipModel.value as any)[key] = value;
        onFxUpdate(key);
    }

    function onFxUpdate(key: ClipFxKey) {
        const src = selectedClip.value;
        if (src && selectedClipIds.value.length > 1) {
            for (const c of clips.value) {
                if (c.id !== src.id && selectedClipIds.value.includes(c.id)) {
                    (c as any)[key] = (src as any)[key];
                }
            }
            d.draw();
        }
        d.restartIfPlaying();
    }

    function resetSelectedClipsFx() {
        if (selectedClipIds.value.length === 0) return;
        pushHistory();
        const defaults = defaultClipFx();
        for (const c of clips.value) {
            if (selectedClipIds.value.includes(c.id)) {
                Object.assign(c, defaults);
            }
        }
        d.draw();
        d.restartIfPlaying();
    }

    function resetClipFx(c: DawClip) {
        pushHistory();
        Object.assign(c, defaultClipFx());
        d.restartIfPlaying();
    }

    function onClipBpmChange() {
        d.draw();
        d.restartIfPlaying();
    }

    function resetClipBpm(c: DawClip) {
        pushHistory();
        c.clipBpm = c.origBpm;
        d.draw();
        d.restartIfPlaying();
    }

    return {
        tapBpm, addTrack, removeTrack, pickFileForTrack,
        transposeKeyStr, transposedKeyLabel, clipCurrentCamelot, selectClipCamelotKey,
        shiftClipPitch, resetClipPitch, addClipFromPath, bringClipToFront, clampSelectedClip,
        splitAtTimeOnTrack, splitAtPlayheadOrSelection, copySelection, cutSelection, pasteClipboard,
        deleteSelectionOrClip, duplicateSelectedClip, snap, isTrackAudible, toggleMute, toggleSolo,
        renameTrack, renameClip, getTrackVerticalColor, setSelectedClipColor, hasClipFx, resetClipFxField,
        onFxUpdate, resetSelectedClipsFx, resetClipFx, onClipBpmChange, resetClipBpm,
    };
}
export type EditClips = ReturnType<typeof createEditClips>;
