// DJ deck controls: CUE and hot cues, loops, beat grid and tempo, pitch and key, waveform
// scrubbing, and cues read back from the file's tags.
import { watch } from 'vue';
import { Notify } from 'quasar';
import { playbackOpt } from '../../scripts/playbackOptions';
import { parseCamelot, semitonesBetweenCamelot, transposeCamelot } from '../../scripts/camelot';
import { estimateGridPhase, HOT_CUE_COLORS, hotCuesFromTags, LOOP_BAR_STEPS, loopLengthSec, parseTagBpm, tapTempo } from '../../logic/playerDeck';
import { DeckState } from './deckState';
import { DeckRender } from './deckRender';
import { DeckScratch } from './deckScratch';
import { DeckEngine } from './deckEngine';

export function createDeckControls(d: DeckState & DeckRender & DeckScratch & DeckEngine) {
    const {
        $1t, t, rt, scrollCanvas, overviewCanvas, durationSec, currentSec, zoomSec, pitchRange, pitchPct,
        loopBarsIdx, loopActive, loopStartSec, loopEndSec, cuePointSec, hotCues, hotCueColors, hotCueNames,
        gridOffsetSec, customBpm, customKey, pitchSemitones, keepPitch, streamMode, hasTrack, activeQtTrack,
        baseBpm, saveDeckMeta, scheduleSaveCuesToFile, drawAll, getReverseBuffer, stopScratchAudio,
        ensureCtx, scheduleKeepPitchStretch, stopSource, getLivePositionSec, startSourceAt, enginePlay,
        enginePause, engineSeek
    } = d;

    watch(() => activeQtTrack.value?.bpm, (newBpm) => {
        const val = parseTagBpm(newBpm);
        if (val > 0 && !customBpm.value && rt.activeWave && !rt.hasSavedGridOffset) {
            gridOffsetSec.value = estimateGridPhase(rt.activeWave, val);
            drawAll();
        } else if (val > 0) {
            drawAll();
        }
    });

    function shiftKeySemitones(delta: number) {
        if (streamMode.value) return;
        pitchSemitones.value = Math.max(-12, Math.min(12, pitchSemitones.value + delta));
        if (rt.sourceNode && rt.audioCtx && $1t.player.value.playing) {
            rt.sourceNode.detune.setValueAtTime(pitchSemitones.value * 100, rt.audioCtx.currentTime);
        }
    }

    function resetBpmAndPitch() {
        customBpm.value = undefined;
        setPitch(0);
        saveDeckMeta();
        drawAll();
    }

    function resetKey() {
        pitchSemitones.value = 0;
        customKey.value = undefined;
        if (rt.sourceNode && rt.audioCtx && $1t.player.value.playing) {
            rt.sourceNode.detune.setValueAtTime(0, rt.audioCtx.currentTime);
        }
        saveDeckMeta();
    }

    function selectCamelotKey(k: string) {
        if (streamMode.value) {
            // No transposition while streaming: only relabel the key
            customKey.value = k;
            pitchSemitones.value = 0;
            saveDeckMeta();
            return;
        }
        const target = parseCamelot(k);
        const origRaw = activeQtTrack.value?.key ?? '';
        const orig = origRaw ? parseCamelot(origRaw) : null;
        if (target && orig) {
            const st = semitonesBetweenCamelot(origRaw, k);
            pitchSemitones.value = st;
            if (rt.sourceNode && rt.audioCtx && $1t.player.value.playing) {
                rt.sourceNode.detune.setValueAtTime(st * 100, rt.audioCtx.currentTime);
            }
            customKey.value = target.letter === orig.letter ? undefined : transposeCamelot(k, -st);
        } else {
            customKey.value = k;
            pitchSemitones.value = 0;
            if (rt.sourceNode && rt.audioCtx && $1t.player.value.playing) {
                rt.sourceNode.detune.setValueAtTime(0, rt.audioCtx.currentTime);
            }
        }
        saveDeckMeta();
    }

    function togglePlay() {
        if (rt.cuePreviewing) {
            rt.cuePreviewing = false;
            return;
        }
        if ($1t.player.value.playing) $1t.player.value.pause();
        else $1t.player.value.play();
    }

    function onCueMouseDown(e: MouseEvent) {
        if (!hasTrack.value) return;
        if (e.shiftKey) {
            clearMainCue();
            return;
        }
        if ($1t.player.value.playing && !rt.cuePreviewing) {
            $1t.player.value.pause();
            const target = cuePointSec.value ?? 0;
            engineSeek(target * 1000, false);
            return;
        }
        if (cuePointSec.value !== null && Math.abs(currentSec.value - cuePointSec.value) <= 0.05) {
            rt.cuePreviewing = true;
            $1t.onLocalAudioPlay();
            startSourceAt(cuePointSec.value);
            return;
        }
        cuePointSec.value = getLivePositionSec();
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    }

    function onCueMouseUp() {
        if (!rt.cuePreviewing) return;
        rt.cuePreviewing = false;
        stopSource();
        $1t.player.value.playing = false;
        const back = cuePointSec.value ?? 0;
        currentSec.value = back;
        $1t.player.value.position = Math.round(back * 1000);
        drawAll();
    }

    function clearMainCue() {
        if (!hasTrack.value || cuePointSec.value === null) return;
        rt.cuePreviewing = false;
        cuePointSec.value = null;
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    }

    function onHotCueClick(idx: number, e: MouseEvent) {
        if (!hasTrack.value) return;
        if (e.shiftKey) {
            clearHotCue(idx);
            return;
        }
        const existing = hotCues.value[idx];
        if (existing === null) {
            hotCues.value[idx] = getLivePositionSec();
            if (!hotCueColors.value[idx]) hotCueColors.value[idx] = HOT_CUE_COLORS[idx];
            saveDeckMeta();
            scheduleSaveCuesToFile();
            drawAll();
        } else {
            rt.cuePreviewing = false;
            engineSeek(existing * 1000);
            if (!$1t.player.value.playing) enginePlay();
        }
    }

    function clearHotCue(idx: number) {
        hotCues.value[idx] = null;
        hotCueColors.value[idx] = null;
        hotCueNames.value[idx] = null;
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    }

    function applyLoopToSource(restartPos?: number) {
        if (!$1t.player.value.playing) return;
        const pos = restartPos !== undefined ? restartPos : getLivePositionSec();
        startSourceAt(pos);
    }

    function toggleAutoLoop() {
        if (!hasTrack.value) return;
        if (loopActive.value) {
            const cur = getLivePositionSec();
            loopActive.value = false;
            applyLoopToSource(cur);
            drawAll();
            return;
        }
        const len = loopLengthSec(baseBpm.value, LOOP_BAR_STEPS[loopBarsIdx.value]);
        const start = getLivePositionSec();
        loopStartSec.value = start;
        loopEndSec.value = Math.min(durationSec.value, start + len);
        loopActive.value = true;
        applyLoopToSource(start);
        drawAll();
    }

    function stepLoopBars(delta: number) {
        loopBarsIdx.value = Math.max(0, Math.min(LOOP_BAR_STEPS.length - 1, loopBarsIdx.value + delta));
        if (loopActive.value && loopStartSec.value !== null) {
            loopEndSec.value = Math.min(durationSec.value, loopStartSec.value + loopLengthSec(baseBpm.value, LOOP_BAR_STEPS[loopBarsIdx.value]));
            applyLoopToSource();
            drawAll();
        }
    }

    function setLoopIn() {
        if (!hasTrack.value) return;
        loopStartSec.value = getLivePositionSec();
        if (loopEndSec.value !== null && loopEndSec.value <= loopStartSec.value) {
            loopEndSec.value = null;
            loopActive.value = false;
            applyLoopToSource();
        } else if (loopActive.value) {
            applyLoopToSource(loopStartSec.value);
        }
        drawAll();
    }

    function setLoopOut() {
        if (!hasTrack.value) return;
        const out = getLivePositionSec();
        if (loopStartSec.value === null) loopStartSec.value = 0;
        if (out > loopStartSec.value + 0.05) {
            loopEndSec.value = out;
            loopActive.value = true;
            applyLoopToSource(loopStartSec.value);
        }
        drawAll();
    }

    function nudgeGrid(deltaSec: number) {
        gridOffsetSec.value = Math.max(0, gridOffsetSec.value + deltaSec);
        rt.hasSavedGridOffset = true;
        rt.beatGridDirty = true;
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    }

    function setGridDownbeat() {
        gridOffsetSec.value = getLivePositionSec();
        rt.hasSavedGridOffset = true;
        rt.beatGridDirty = true;
        saveDeckMeta();
        scheduleSaveCuesToFile();
        drawAll();
    }

    function scaleBpm(mult: number) {
        const next = baseBpm.value * mult;
        if (next >= 40 && next <= 260) {
            customBpm.value = Math.round(next * 10) / 10;
            rt.beatGridDirty = true;
            saveDeckMeta();
            scheduleSaveCuesToFile();
            drawAll();
        }
    }

    function tapBpm() {
        const res = tapTempo(rt.tapTimes, performance.now());
        rt.tapTimes = res.times;
        if (res.bpm !== undefined) {
            customBpm.value = res.bpm;
            rt.beatGridDirty = true;
            saveDeckMeta();
            scheduleSaveCuesToFile();
            drawAll();
        }
    }

    function setPitch(pct: number) {
        const clamped = Math.max(-pitchRange.value, Math.min(pitchRange.value, Math.round(pct * 10) / 10));
        pitchPct.value = clamped;
        if (streamMode.value) {
            if (rt.mediaEl) rt.mediaEl.playbackRate = 1 + clamped / 100;
            return;
        }
        if (rt.sourceNode && rt.audioCtx && $1t.player.value.playing) {
            const cur = getLivePositionSec();
            rt.startOffsetSec = cur;
            rt.startCtxTime = rt.audioCtx.currentTime;
            const bufRate = (keepPitch.value && rt.stretchedBuffer && rt.stretchedForPath === rt.loadedPath) ? rt.stretchedRate : 1;
            rt.sourceNode.playbackRate.setValueAtTime((1 + clamped / 100) / bufRate, rt.audioCtx.currentTime);
        }
        if (keepPitch.value) {
            scheduleKeepPitchStretch();
        }
    }

    function onScrollWheel(e: WheelEvent) {
        const factor = e.deltaY > 0 ? 1.18 : 0.85;
        zoomSec.value = Math.max(3, Math.min(36, zoomSec.value * factor));
        drawAll();
    }

    function onScrollMouseDown(e: MouseEvent) {
        if (!hasTrack.value || !scrollCanvas.value) return;
        const rect = scrollCanvas.value.getBoundingClientRect();
        const startX = e.clientX;
        const wasPlaying = $1t.player.value.playing;
        const baseSec = getLivePositionSec();
        const secPerPx = zoomSec.value / Math.max(1, rect.width);
        rt.isScrubbing = true;
        rt.scratchSmoothVel = 0;
        rt.scratchLastMoveMs = performance.now();
        let lastTarget = baseSec;
        let lastTime = performance.now();
        if (wasPlaying) {
            enginePause();
        }
        if (!streamMode.value) {
            ensureCtx().then(() => {
                if (rt.activeBuffer) getReverseBuffer(rt.activeBuffer);
            });
        }

        const onMove = (ev: MouseEvent) => {
            const dx = ev.clientX - startX;
            const target = Math.max(0, Math.min(durationSec.value, baseSec - dx * secPerPx));
            const now = performance.now();
            const dt = Math.max(0.006, (now - lastTime) / 1000);
            const instVel = (target - lastTarget) / dt;
            rt.scratchSmoothVel = rt.scratchSmoothVel * 0.45 + instVel * 0.55;
            rt.scratchLastMoveMs = now;
            lastTarget = target;
            lastTime = now;
            currentSec.value = target;
            $1t.player.value.position = Math.round(target * 1000);
        };
        const onUp = (ev: MouseEvent) => {
            rt.isScrubbing = false;
            rt.scratchSmoothVel = 0;
            stopScratchAudio(false);
            const isClick = Math.abs(ev.clientX - startX) < 3;
            const target = isClick
                ? Math.max(0, Math.min(durationSec.value, baseSec + (ev.clientX - rect.left - rect.width * 0.5) * secPerPx))
                : currentSec.value;
            currentSec.value = target;
            $1t.player.value.position = Math.round(target * 1000);
            if (wasPlaying || (isClick && playbackOpt($1t.settings.value, 'playOnSeek'))) {
                startSourceAt(target);
            } else {
                drawAll();
            }
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
        };
        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    function onOverviewMouseDown(e: MouseEvent) {
        if (!hasTrack.value || !overviewCanvas.value) return;
        const rect = overviewCanvas.value.getBoundingClientRect();
        rt.isScrubbing = true;
        const previewAt = (clientX: number) => {
            const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / Math.max(1, rect.width)));
            const target = ratio * durationSec.value;
            currentSec.value = target;
            $1t.player.value.position = Math.round(target * 1000);
        };
        previewAt(e.clientX);
        const onMove = (ev: MouseEvent) => previewAt(ev.clientX);
        const onUp = () => {
            rt.isScrubbing = false;
            engineSeek(currentSec.value * 1000);
            window.removeEventListener('mousemove', onMove);
            window.removeEventListener('mouseup', onUp);
        };
        window.addEventListener('mousemove', onMove);
        window.addEventListener('mouseup', onUp);
    }

    /// Cues and beat grid read from the file's tags, and cue-save errors (`trackCues` events)
    function onTrackCuesEvent(json: any) {
        if (json.action === 'trackCuesLoaded') {
            if (!json.ok || json.path !== rt.loadedPath || !json.data) return;
            if (!json.data.hasEmbedded) return;
            if (json.data.hasCueTags) {
                const tags = hotCuesFromTags(json.data.hotCues || []);
                hotCues.value = tags.cues;
                hotCueColors.value = tags.colors;
                hotCueNames.value = tags.names;
                cuePointSec.value = typeof json.data.mainCueMs === 'number' ? json.data.mainCueMs / 1000 : null;
            }
            const bg = json.data.beatgrid?.terminal;
            if (bg && typeof bg.positionSec === 'number' && Number.isFinite(bg.positionSec)) {
                gridOffsetSec.value = Math.max(0, bg.positionSec);
                rt.hasSavedGridOffset = true;
                if (typeof bg.bpm === 'number' && Number.isFinite(bg.bpm) && bg.bpm >= 40 && bg.bpm <= 260) {
                    customBpm.value = Math.round(bg.bpm * 100) / 100;
                }
            } else if (!customBpm.value && !activeQtTrack.value?.bpm && typeof json.data.autotags?.bpm === 'number' && json.data.autotags.bpm >= 40 && json.data.autotags.bpm <= 260) {
                customBpm.value = Math.round(json.data.autotags.bpm * 100) / 100;
            }
            saveDeckMeta();
            drawAll();
            return;
        }
        if (json.action === 'trackCuesSaved' && !json.ok) {
            Notify.create({
                message: `${t('player.cueSaveError')}: ${json.error || ''}`,
                color: 'warning',
                textColor: 'black',
                position: 'top-right',
                timeout: 3000,
            });
        }
    }

    return {
        shiftKeySemitones, resetBpmAndPitch, resetKey, selectCamelotKey, togglePlay, onCueMouseDown,
        onCueMouseUp, clearMainCue, onHotCueClick, clearHotCue, toggleAutoLoop, stepLoopBars, setLoopIn,
        setLoopOut, nudgeGrid, setGridDownbeat, scaleBpm, tapBpm, setPitch, onScrollWheel, onScrollMouseDown,
        onOverviewMouseDown, onTrackCuesEvent,
    };
}
export type DeckControls = ReturnType<typeof createDeckControls>;
