import { describe, expect, it } from 'vitest';
import { matchScore, NAV_ITEMS, navItemFor, searchCommands, sidebarItems, type Command } from './shellNav';

describe('navItemFor', () => {
    it('maps every route of the old tabs to its sidebar item (ADR 004 keeps the routes)', () => {
        expect(navItemFor('/library')).toBe('library');
        expect(navItemFor('/library/export')).toBe('export');
        expect(navItemFor('/tag')).toBe('tag');
        expect(navItemFor('/playlists')).toBe('playlists');
        expect(navItemFor('/discovery')).toBe('discovery');
        expect(navItemFor('/explorer')).toBe('explorer');
        expect(navItemFor('/edit')).toBe('edit');
        expect(navItemFor('/stream')).toBe('stream');
        for (const p of ['/autotagger', '/autotagger/status', '/renamer', '/loudness', '/converter', '/analyzer', '/repair']) {
            expect(navItemFor(p)).toBe('tools');
        }
    });

    it('selects nothing on Home and pages outside the sidebar', () => {
        expect(navItemFor('/')).toBeNull();
        expect(navItemFor('/ui-gallery')).toBeNull();
        expect(navItemFor('/tagging')).toBeNull();
    });

    it('keeps the Playlists screen out of the sidebar, reachable by its route and the palette', () => {
        expect(sidebarItems('library').map(i => i.name)).not.toContain('playlists');
        expect(NAV_ITEMS.map(i => i.name)).toContain('playlists');
    });

    it('has unique names', () => {
        expect(new Set(NAV_ITEMS.map(i => i.name)).size).toBe(NAV_ITEMS.length);
    });
});

describe('matchScore', () => {
    it('ranks a prefix over a word prefix over a substring over letters in order', () => {
        expect(matchScore('Playlists', 'play')).toBe(4);
        expect(matchScore('Export & Sync', 'sync')).toBe(3);
        expect(matchScore('Discovery', 'cove')).toBe(2);
        expect(matchScore('Export & Sync', 'exs')).toBe(1);
        expect(matchScore('Edit', 'zz')).toBe(0);
    });

    it('ignores case and accents, and matches anything for an empty query', () => {
        expect(matchScore('Configurações', 'configuracoes')).toBe(4);
        expect(matchScore('Coleção', 'COLE')).toBe(4);
        expect(matchScore('Anything', '  ')).toBe(1);
    });
});

describe('searchCommands', () => {
    const cmds: Command[] = [
        { id: 'a', label: 'Explorer', kind: 'Go to', icon: '' },
        { id: 'b', label: 'Export & Sync', kind: 'Go to', icon: '' },
        { id: 'c', label: 'Sets / Friday night', kind: 'Playlist', icon: '' },
        { id: 'd', label: 'Configurações', kind: 'Action', icon: '', keywords: 'settings preferences' },
    ];

    it('keeps the order for an empty query and limits the results', () => {
        expect(searchCommands(cmds, '').map(c => c.id)).toEqual(['a', 'b', 'c', 'd']);
        expect(searchCommands(cmds, '', 2)).toHaveLength(2);
    });

    it('puts the best match first and drops the rest', () => {
        expect(searchCommands(cmds, 'sync').map(c => c.id)).toEqual(['b']);
        expect(searchCommands(cmds, 'fri').map(c => c.id)).toEqual(['c']);
        expect(searchCommands(cmds, 'exp').map(c => c.id)).toEqual(['a', 'b']);
    });

    it('finds a command by its keywords, below a label match', () => {
        expect(searchCommands(cmds, 'settings').map(c => c.id)).toEqual(['d']);
    });
});
