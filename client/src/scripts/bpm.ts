function computeBandOnsetSlice(
    ch0: Float32Array,
    ch1: Float32Array | null,
    sr: number,
    startSample: number,
    numFrames: number,
    hop: number
): Float32Array {
    // 3-band crossover: Low (<180 Hz), Mid (180..2200 Hz), High (>2200 Hz)
    const aLow = (2 * Math.PI * 180) / (sr + 2 * Math.PI * 180);
    const aHigh = (2 * Math.PI * 2200) / (sr + 2 * Math.PI * 2200);
    const eLow = new Float32Array(numFrames);
    const eMid = new Float32Array(numFrames);
    const eHigh = new Float32Array(numFrames);
    let lp1 = 0;
    let lp2 = 0;

    for (let f = 0; f < numFrames; f++) {
        const base = startSample + f * hop;
        let sL = 0;
        let sM = 0;
        let sH = 0;
        for (let i = 0; i < hop; i++) {
            const idx = base + i;
            const x = ch1 ? 0.5 * (ch0[idx] + ch1[idx]) : ch0[idx];
            lp1 += aLow * (x - lp1);
            lp2 += aHigh * (x - lp2);
            const low = lp1;
            const mid = lp2 - lp1;
            const high = x - lp2;
            sL += low * low;
            sM += mid * mid;
            sH += high * high;
        }
        eLow[f] = Math.log1p(120 * Math.sqrt(sL / hop));
        eMid[f] = Math.log1p(120 * Math.sqrt(sM / hop));
        eHigh[f] = Math.log1p(120 * Math.sqrt(sH / hop));
    }

    // Half-wave rectified onset flux per band
    const raw = new Float32Array(numFrames);
    for (let f = 1; f < numFrames; f++) {
        const dL = Math.max(0, eLow[f] - eLow[f - 1]);
        const dM = Math.max(0, eMid[f] - eMid[f - 1]);
        const dH = Math.max(0, eHigh[f] - eHigh[f - 1]);
        raw[f] = 1.5 * dL + 1.0 * dM + 0.65 * dH;
    }

    // Adaptive local-mean subtraction (+/- 15 frames = +/- 150ms) so only true rhythmic transients remain
    const onset = new Float32Array(numFrames);
    const win = 15;
    let maxVal = 0;
    for (let f = 0; f < numFrames; f++) {
        const a = Math.max(0, f - win);
        const b = Math.min(numFrames - 1, f + win);
        let sum = 0;
        for (let k = a; k <= b; k++) sum += raw[k];
        const mean = sum / (b - a + 1);
        const v = Math.max(0, raw[f] - mean * 1.15);
        onset[f] = v;
        if (v > maxVal) maxVal = v;
    }
    if (maxVal > 0) {
        for (let f = 0; f < numFrames; f++) onset[f] /= maxVal;
    }
    return onset;
}

function scoreComb(onset: Float32Array, frameRate: number, bpmCand: number): number {
    const period = (60 / bpmCand) * frameRate;
    const p1 = Math.round(period);
    const p2 = Math.round(period * 2);
    const p4 = Math.round(period * 4);
    const n = onset.length;
    const count = n - p4;
    if (count <= 0) return 0;

    let comb = 0;
    for (let f = 0; f < count; f++) {
        const o = onset[f];
        if (o <= 0) continue;
        comb += o * (onset[f + p1] + 0.65 * onset[f + p2] + 0.40 * onset[f + p4]);
    }
    return comb / count;
}

function scoreGrid(onset: Float32Array, frameRate: number, bpmCand: number): number {
    const period = (60 / bpmCand) * frameRate;
    const n = onset.length;
    const pInt = Math.max(2, Math.round(period));
    let bestGrid = 0;
    for (let phase = 0; phase < pInt; phase++) {
        let onBeat = 0;
        let hits = 0;
        let beats = 0;
        for (let pos = phase; pos + 2 < n; pos += period) {
            const idx = Math.round(pos);
            const pk = Math.max(onset[Math.max(0, idx - 1)], onset[idx], onset[Math.min(n - 1, idx + 1)]);
            onBeat += pk;
            if (pk > 0.12) hits++;
            beats++;
        }
        if (beats === 0) continue;
        const avgOn = onBeat / beats;
        const hitRatio = hits / beats;
        const score = avgOn * (0.4 + 0.6 * hitRatio);
        if (score > bestGrid) bestGrid = score;
    }
    return bestGrid;
}

function tempoPrior(bpmCand: number): number {
    // Broad perceptual tempo prior centered at 112 BPM (keeps 80..145 natural while suppressing <72 and >160)
    const z = Math.log2(bpmCand / 112) / 0.70;
    return Math.exp(-0.5 * z * z);
}

/** Detect BPM from a decoded AudioBuffer using 3-band onset + comb/grid scoring. */
export function detectBpmFromBuffer(buf: AudioBuffer): number {
    try {
        const sr = buf.sampleRate;
        const ch0 = buf.getChannelData(0);
        const ch1 = buf.numberOfChannels > 1 ? buf.getChannelData(1) : null;
        const hop = Math.max(1, Math.floor(sr * 0.01)); // 100 Hz onset resolution
        const frameRate = sr / hop;

        // Sample up to 3 representative 25s sections (22%, 48%, 72%) or full track if short
        const sliceSec = Math.min(buf.duration, 25);
        const numFrames = Math.floor((sliceSec * sr) / hop);
        if (numFrames < 300) return 120;

        const positions = buf.duration > 55
            ? [0.22, 0.48, 0.72].map(frac => Math.max(0, Math.floor((buf.duration - sliceSec) * frac * sr)))
            : [Math.max(0, Math.floor(((buf.duration - sliceSec) / 2) * sr))];

        const onsets = positions
            .map(pos => computeBandOnsetSlice(ch0, ch1, sr, pos, numFrames, hop))
            .filter(o => o.some(v => v > 0.05));
        if (onsets.length === 0) return 120;

        // Coarse-to-fine comb scan across 60..185 BPM (0.25 BPM steps)
        const scores: { bpm: number; score: number }[] = [];
        for (let b = 60.0; b <= 185.0; b += 0.25) {
            let totalComb = 0;
            for (const onset of onsets) {
                totalComb += scoreComb(onset, frameRate, b);
            }
            scores.push({ bpm: b, score: totalComb * tempoPrior(b) });
        }

        // Pick top distinct tempo peaks + their octave (2x, 0.5x) and 3:2 / 2:3 counterparts
        const sorted = [...scores].sort((a, b) => b.score - a.score);
        const candidates = new Set<number>();
        for (const item of sorted) {
            if (candidates.size >= 14) break;
            if (!Array.from(candidates).some(c => Math.abs(c - item.bpm) < 1.5)) {
                candidates.add(item.bpm);
                if (item.bpm * 2 <= 185) candidates.add(item.bpm * 2);
                if (item.bpm * 0.5 >= 60) candidates.add(item.bpm * 0.5);
                if (item.bpm * (2 / 3) >= 60) candidates.add(Number((item.bpm * (2 / 3)).toFixed(2)));
                if (item.bpm * 1.5 <= 185) candidates.add(Number((item.bpm * 1.5).toFixed(2)));
                if (item.bpm * 0.75 >= 60) candidates.add(Number((item.bpm * 0.75).toFixed(2)));
                if (item.bpm * (4 / 3) <= 185) candidates.add(Number((item.bpm * (4 / 3)).toFixed(2)));
            }
        }

        let bestBpm = sorted[0]?.bpm ?? 120;
        let bestTotal = -1;
        for (const cand of candidates) {
            let totalComb = 0;
            let totalGrid = 0;
            for (const onset of onsets) {
                totalComb += scoreComb(onset, frameRate, cand);
                totalGrid += scoreGrid(onset, frameRate, cand);
            }
            const avgComb = totalComb / onsets.length;
            const avgGrid = totalGrid / onsets.length;
            const combined = (avgComb * 2.5 + avgGrid * 1.8) * tempoPrior(cand);
            if (combined > bestTotal) {
                bestTotal = combined;
                bestBpm = cand;
            }
        }

        // Fine refinement (+/- 0.5 BPM in 0.02 BPM steps)
        let fineBpm = bestBpm;
        let fineScore = -1;
        for (let b = Math.max(60, bestBpm - 0.5); b <= Math.min(185, bestBpm + 0.5); b += 0.02) {
            let s = 0;
            for (const onset of onsets) {
                s += scoreGrid(onset, frameRate, b);
            }
            if (s > fineScore) {
                fineScore = s;
                fineBpm = b;
            }
        }

        // Snap to integer if within 0.14 BPM (most studio tracks are exact integer BPMs)
        const nearestInt = Math.round(fineBpm);
        if (Math.abs(fineBpm - nearestInt) <= 0.14) return nearestInt;
        return Number(fineBpm.toFixed(1));
    } catch {
        return 120;
    }
}
