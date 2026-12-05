// External player APIs (YouTube, Spotify, SoundCloud), each loaded once (6.3, from StreamPlayerDock)

declare global {
    interface Window { YT?: any; onYouTubeIframeAPIReady?: () => void; onSpotifyIframeApiReady?: (api: any) => void; spotifyIframeApi?: any; SC?: any; }
}

let ytApi: Promise<any> | undefined;
let spotifyApi: Promise<any> | undefined;
let scApi: Promise<any> | undefined;

function loadScript(src: string, onload?: () => void) {
    const script = document.createElement('script');
    script.src = src;
    script.async = true;
    if (onload) script.onload = onload;
    document.head.appendChild(script);
}

export function loadYouTube(): Promise<any> {
    ytApi ??= new Promise((res) => {
        if (window.YT?.loaded) return res(window.YT);
        window.onYouTubeIframeAPIReady = () => res(window.YT);
        loadScript('https://www.youtube.com/iframe_api');
    });
    return ytApi;
}

export function loadSpotify(): Promise<any> {
    spotifyApi ??= new Promise((res) => {
        if (window.spotifyIframeApi) return res(window.spotifyIframeApi);
        window.onSpotifyIframeApiReady = (api) => { window.spotifyIframeApi = api; res(api); };
        loadScript('https://open.spotify.com/embed/iframe-api/v1');
    });
    return spotifyApi;
}

/// SoundCloud Widget API (https://developers.soundcloud.com/docs/api/html5-widget)
export function loadSoundCloud(): Promise<any> {
    scApi ??= new Promise((res) => {
        if (window.SC?.Widget) return res(window.SC);
        loadScript('https://w.soundcloud.com/player/api.js', () => res(window.SC));
    });
    return scApi;
}
