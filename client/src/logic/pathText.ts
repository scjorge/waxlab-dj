// Shortening of long paths for one-line display (WlPathText). The full path stays in a tooltip.

/** The last `segments` parts of `path` after an ellipsis (`…/edits/song.wav`), so the file name
 *  stays visible; a path with that many parts or fewer comes back whole. Both separators count. */
export function tailPath(path: string, segments = 3): string {
    const parts = path.split(/[/\\]/).filter(Boolean);
    if (segments < 1 || parts.length <= segments) return path;
    return `…/${parts.slice(-segments).join('/')}`;
}
