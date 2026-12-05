import { get1t } from "./onetagger";
import { playbackOpt } from "./playbackOptions";
import { httpUrl, wsUrl } from "./utils";
import { encodeAction } from './protocol';

const WAVES = 180;

export interface PlayerHistoryEntry {
    path: string;
    title?: string;
    artists: string[];
    playedAt: number;
}

class Player {
    waveform: number[] = [];
    playing: boolean = false;
    position: number = 0;
    duration: number = 1;
    volume: number = 0.5;
    wasPlaying: boolean = false;
    title?: string;
    artists: string[] = [];
    audio: HTMLAudioElement = new Audio();
    path?: string;
    history: PlayerHistoryEntry[] = [];
    historyIndex: number = -1;
    _navigatingHistory: boolean = false;

    // Using _ instead of private because of reactivity proxy
    _waveformLock: boolean[] = [];
    _waveformPath?: string;
    _playerLoadPromise?: Promise<any>;
    _playerLoadResolve?: any;
    _djEngine?: {
        loadTrack: (path: string) => void;
        play: () => void;
        pause: () => void;
        seek: (posMs: number) => void;
        setVolume: (vol: number) => void;
        stop: () => void;
    };

    constructor() {
        // Setup
        this.generateDefaultWaveform();
        setInterval(() => {
            if (this._djEngine) return;
            if (this.position > this.duration) {
                const $1t = get1t();
                // Auto play next track
                if (playbackOpt($1t.settings.value, 'autoPlayNext')) {
                    $1t.onQuickTagEvent('changeTrack', { offset: 1 });
                } else {
                    this.pause();
                }
            }

            if (this.playing)
                this.position += 150;
        }, 150);
    }

    // Stop & reset player
    stop() {
        if (this._djEngine) {
            this._djEngine.stop();
        }
        this.pause();
        const $1t = get1t();
        $1t.send('playerStop');
        this.position = 0;
        this.duration = 1;
        this.title = undefined;
        this.artists = [];
        this.path = undefined;
        this.generateDefaultWaveform();
    }

    // Fill waveform array with empty data
    generateDefaultWaveform() {
        for (let i=0; i < WAVES; i++) {
            this.waveform[i] = 0;
        }
    }

    // Start generating waveform in background
    async generateWaveform(path: string) {
        this._waveformPath = path;
        // Resolve locks
        this._waveformLock.push(true);
        while (this._waveformLock.length > 1) {
            await new Promise((res) => setTimeout(() => res(null), 50));
            if (path != this._waveformPath) {
                this._waveformLock.pop();
                return;
            }
        }
        await this._generateWaveformInner(path);
    }

    // Actually generate the waveform
    async _generateWaveformInner(path: string) {
        const $1t = get1t();
        this.generateDefaultWaveform();
        let waveformIndex = 0;
        // Separate socket = separate thread
        const ws = new WebSocket(wsUrl());
        ws.addEventListener('message', (event) => {
            // Lock
            if (this._waveformLock.length > 1) {
                ws.close();
                this._waveformLock.pop();
                return;
            }

            const json = JSON.parse(event.data);
            // New wave
            if (json.action == 'waveformWave') {
                this.waveform[waveformIndex] = json.wave;
                waveformIndex++;
            }
            // Finish
            if (json.action == 'waveformDone' || json.action == 'error') {
                ws.close();
                this._waveformLock.pop();

                // Autoplay, delay just in case for windows
                setTimeout(() => {
                    if (playbackOpt($1t.settings.value, 'continuePlayback') && this.wasPlaying) {
                        this.play();
                        this.wasPlaying = false;
                    }
                }, 100);
            }
            // Will be ignored, just for updating
            ws.send(encodeAction('_waveformRead'));
        });
        // Start loading on connection
        ws.addEventListener('open', (_) => {
            ws.send(encodeAction('waveform', { path }));
        });

        // Auto play on unix systems (on Windows it causes errors, because file is read twice)
        if ($1t.info.value.os != 'windows' && playbackOpt($1t.settings.value, 'continuePlayback') && this.wasPlaying) {
            this.play();
            this.wasPlaying = false;
        }
    }

    // Start playback
    async play() {
        const $1t = get1t();
        // Only one audio at a time
        $1t.onLocalAudioPlay();

        // DJ WebAudio engine
        if (this._djEngine) {
            this._djEngine.play();
            return;
        }
            
        // Client side player
        if ($1t.settings.value.clientSidePlayer) {
            this.playing = false;
            this.audio.play();
            return;
        }

        // Wait for load
        if (this._playerLoadPromise) {
            await this._playerLoadPromise;
            this._playerLoadPromise = undefined;
        }
        // Start playing
        $1t.send("playerPlay");
        this.playing = true;
    }

    // Pause playback
    pause() {
        const $1t = get1t();
        if (this._djEngine) {
            this._djEngine.pause();
            this.playing = false;
            this.wasPlaying = false;
            return;
        }
        if ($1t.settings.value.clientSidePlayer) this.audio.pause();
        else $1t.send("playerPause");
        this.playing = false;
        this.wasPlaying = false;
    }

    // Seek to position (ms)
    seek(pos: number) {
        const $1t = get1t();
        if (this._djEngine) {
            this._djEngine.seek(pos);
            this.position = pos;
            return;
        }
        this.playing = false;

        if ($1t.settings.value.clientSidePlayer) {
            this.audio.currentTime = pos / 1000.0;
        } else {
            $1t.send("playerSeek", { pos })
        }
        this.position = pos;
    }

    // Set volume
    setVolume(volume: number | undefined | null) {
        if (volume === undefined || volume === null) return;
        this.volume = volume;
        if (this._djEngine) {
            this._djEngine.setVolume(volume);
        }
        this.audio.volume = volume;
        get1t().send("playerVolume", {volume});
    }

    // Load track to play
    loadTrack(path: string) {
        const $1t = get1t();
        this._recordHistory(path);

        if (this._djEngine) {
            this.path = path;
            this._djEngine.loadTrack(path);
            return;
        }

        // Setup client-side audio player
        if ($1t.settings.value.clientSidePlayer) {
            this.audio.pause();
            this.playing = false;
            this.audio = new Audio(`${httpUrl()}/audio?path=${encodeURIComponent(path)}`);
            this.audio.volume = this.volume;
            const cb = () => {
                this.playing = !this.audio.paused;
                this.position = Math.round(this.audio.currentTime * 1000);
            }
            this.audio.addEventListener('playing', cb);
        }

        // Server side
        this._playerLoadPromise = new Promise((res) => this._playerLoadResolve = res);
        $1t.send("playerLoad", { path });
        this.generateWaveform(path);

        this.path = path;
    }

    _recordHistory(path: string) {
        if (this._navigatingHistory || !path) return;
        const cur = this.historyIndex >= 0 ? this.history[this.historyIndex] : undefined;
        if (cur && cur.path === path) {
            cur.playedAt = Date.now();
            return;
        }
        if (this.historyIndex < this.history.length - 1) {
            this.history = this.history.slice(0, this.historyIndex + 1);
        }
        const fallbackTitle = path.split(/[\\/]/).pop() || path;
        this.history.push({
            path,
            title: fallbackTitle,
            artists: [],
            playedAt: Date.now(),
        });
        if (this.history.length > 100) {
            this.history.shift();
        }
        this.historyIndex = this.history.length - 1;
    }

    updateCurrentHistoryMeta(title?: string, artists?: string[]) {
        if (this.historyIndex < 0 || this.historyIndex >= this.history.length) return;
        const entry = this.history[this.historyIndex];
        if (!entry || entry.path !== this.path) return;
        if (title) entry.title = title;
        if (artists) entry.artists = artists;
    }

    _loadHistoryIndex(idx: number) {
        if (idx < 0 || idx >= this.history.length) return;
        const wasPlaying = this.playing;
        this.historyIndex = idx;
        const target = this.history[idx];
        this._navigatingHistory = true;
        try {
            this.loadTrack(target.path);
        } finally {
            this._navigatingHistory = false;
        }
        if (wasPlaying) {
            setTimeout(() => {
                if (this.path === target.path && !this.playing) this.play();
            }, 120);
        }
    }

    goBack() {
        if (this.historyIndex > 0) {
            this._loadHistoryIndex(this.historyIndex - 1);
        }
    }

    goForward() {
        if (this.historyIndex < this.history.length - 1) {
            this._loadHistoryIndex(this.historyIndex + 1);
        }
    }

    jumpToHistory(idx: number) {
        if (idx < 0 || idx >= this.history.length) return;
        this.historyIndex = idx;
        const target = this.history[idx];
        this._navigatingHistory = true;
        try {
            this.loadTrack(target.path);
        } finally {
            this._navigatingHistory = false;
        }
        setTimeout(() => {
            if (this.path === target.path && !this.playing) this.play();
        }, 120);
    }

    clearHistory() {
        if (this.path && this.historyIndex >= 0 && this.history[this.historyIndex]) {
            this.history = [this.history[this.historyIndex]];
            this.historyIndex = 0;
        } else {
            this.history = [];
            this.historyIndex = -1;
        }
    }
}

export { Player, WAVES };