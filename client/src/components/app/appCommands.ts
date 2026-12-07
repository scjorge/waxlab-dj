// The command palette's commands (ADR 004): every sidebar screen, every playlist, and the app's
// actions. Labels are translated here; what each command does is in `runAppCommand`.
import type { Router } from 'vue-router';
import { NAV_ITEMS, type Command } from '../../logic/shellNav';

export type AppAction = 'settings' | 'tasks' | 'transfers';

const ACTIONS: { id: AppAction; label: string; icon: string; keywords: string }[] = [
    { id: 'settings', label: 'palette.settings', icon: 'mdi-cog-outline', keywords: 'settings preferences options configurações' },
    { id: 'tasks', label: 'palette.tasks', icon: 'mdi-format-list-checks', keywords: 'jobs log background tarefas' },
    { id: 'transfers', label: 'palette.transfers', icon: 'mdi-swap-vertical', keywords: 'copy move transfer drive transferências' },
];

/** The fields of a playlist node the palette needs */
type PaletteNode = { nodeId: string; name: string; kind: 'folder' | 'playlist' | 'smart' };

export function appCommands(t: (key: string) => string, nodes: PaletteNode[]): Command[] {
    return [
        ...NAV_ITEMS.map(i => ({ id: `nav:${i.name}`, label: t(i.label), kind: t('palette.kind.goto'), icon: i.icon, keywords: i.name })),
        ...nodes.filter(n => n.kind !== 'folder').map(n => ({
            id: `playlist:${n.nodeId}`, label: n.name, kind: t('palette.kind.playlist'),
            icon: n.kind === 'smart' ? 'mdi-playlist-star' : 'mdi-playlist-music-outline',
        })),
        ...ACTIONS.map(a => ({ id: `action:${a.id}`, label: t(a.label), kind: t('palette.kind.action'), icon: a.icon, keywords: a.keywords })),
    ];
}

export interface CommandTargets {
    router: Router;
    toolsPath: string;
    selectPlaylist: (nodeId: string) => void;
    action: (a: AppAction) => void;
}

/** Run a command of `appCommands` */
export function runAppCommand(id: string, to: CommandTargets) {
    const [kind, value] = [id.slice(0, id.indexOf(':')), id.slice(id.indexOf(':') + 1)];
    if (kind === 'nav') {
        const item = NAV_ITEMS.find(i => i.name === value);
        if (item) to.router.push(item.name === 'tools' ? to.toolsPath : item.path);
    } else if (kind === 'playlist') {
        to.selectPlaylist(value);
        to.router.push('/playlists');
    } else if (kind === 'action') {
        to.action(value as AppAction);
    }
}
