// The app shell (ADR 004): the sidebar's groups and items, which item a route belongs to, and the
// command palette's search. Pure: labels come in already translated.

export type NavGroup = 'library' | 'create';

export interface NavItem {
    /** Stable id: data-test `nav-<name>` and the palette's command id */
    name: string;
    group: NavGroup;
    /** i18n key of the label */
    label: string;
    icon: string;
    /** Where it goes; `tools` goes to the last tool used */
    path: string;
    /** False keeps it out of the sidebar: the route and the command palette still reach it */
    sidebar?: false;
}

/** The sidebar, in display order. The routes are the ones the app had with tabs (ADR 004). */
export const NAV_ITEMS: NavItem[] = [
    { name: 'library', group: 'library', label: 'library.tabCollection', icon: 'mdi-bookshelf', path: '/library' },
    { name: 'tag', group: 'library', label: 'nav.tag', icon: 'mdi-tag-outline', path: '/tag' },
    { name: 'playlists', group: 'library', label: 'nav.playlists', icon: 'mdi-playlist-music-outline', path: '/playlists', sidebar: false },
    { name: 'discovery', group: 'library', label: 'nav.discovery', icon: 'mdi-compass-outline', path: '/discovery' },
    { name: 'explorer', group: 'library', label: 'nav.explorer', icon: 'mdi-folder-outline', path: '/explorer' },
    { name: 'export', group: 'library', label: 'library.tabExport', icon: 'mdi-sync', path: '/library/export' },
    { name: 'edit', group: 'create', label: 'nav.edit', icon: 'mdi-content-cut', path: '/edit' },
    { name: 'stream', group: 'create', label: 'nav.stream', icon: 'mdi-access-point', path: '/stream' },
    { name: 'tools', group: 'create', label: 'nav.tools', icon: 'mdi-toolbox-outline', path: '/autotagger' },
];

/** The items the sidebar shows in a group, in display order */
export function sidebarItems(group: NavGroup): NavItem[] {
    return NAV_ITEMS.filter(i => i.group === group && i.sidebar !== false);
}

/** The routes of the Tools item (its sub-tabs) */
export const TOOL_ROUTES = ['/autotagger', '/renamer', '/loudness', '/converter', '/analyzer', '/repair', '/tools'];

/** The sidebar item a route belongs to; null on Home and pages outside the sidebar */
export function navItemFor(path: string): string | null {
    const under = (p: string) => path === p || path.startsWith(`${p}/`);
    if (under('/library/export')) return 'export';
    if (TOOL_ROUTES.some(under)) return 'tools';
    return NAV_ITEMS.find(i => i.name !== 'tools' && i.name !== 'export' && under(i.path))?.name ?? null;
}

export interface Command {
    id: string;
    label: string;
    /** What kind of thing it is, shown on the right: "Go to", "Playlist", "Action" */
    kind: string;
    icon: string;
    /** Extra words that find it (the English label in Portuguese, synonyms) */
    keywords?: string;
}

/** How well `query` matches `text`: a word prefix beats a prefix inside a word, which beats letters
 *  in order. 0 is no match. Case and accents are ignored. */
export function matchScore(text: string, query: string): number {
    const q = fold(query.trim());
    if (!q) return 1;
    const s = fold(text);
    if (s.startsWith(q)) return 4;
    if (s.split(/[\s/·\-_]+/).some(w => w.startsWith(q))) return 3;
    if (s.includes(q)) return 2;
    let i = 0;
    for (const ch of s) if (ch === q[i]) i++;
    return i === q.length ? 1 : 0;
}

/** The commands that match, best first, keeping the given order among equals; at most `limit` */
export function searchCommands(commands: Command[], query: string, limit = 12): Command[] {
    return commands
        .map((c, order) => ({ c, order, score: Math.max(matchScore(c.label, query), keywordScore(c, query)) }))
        .filter(r => r.score > 0)
        .sort((a, b) => b.score - a.score || a.order - b.order)
        .slice(0, limit)
        .map(r => r.c);
}

/** A keyword match ranks one step below the same match on the label (letters in order: none) */
function keywordScore(c: Command, query: string): number {
    return c.keywords ? Math.max(0, matchScore(c.keywords, query) - 1) : 0;
}

function fold(s: string): string {
    return s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
}
