// Edit project folders (spec docs/specs/edit-project-folders.md): the folders come from the
// backend with the project list. Pure helpers for the projects hub and the one-time migration of
// the folders the interface used to keep in localStorage.
import type { EditProjectFolder, EditProjectSummary, LegacyFolders } from '../generated/protocol';

/** The localStorage key the folders lived under before they moved to the backend */
export const LEGACY_FOLDERS_KEY = 'waxlab_edit_folders_v1';

/** The old localStorage value (`{ folders, map }`) as the backend's import takes it; null when
 *  there is nothing usable */
export function legacyFoldersPayload(raw: string | null): LegacyFolders | null {
    if (!raw) return null;
    let data: unknown;
    try { data = JSON.parse(raw); } catch { return null; }
    if (!data || typeof data !== 'object') return null;
    const { folders, map } = data as { folders?: unknown; map?: unknown };
    const list = Array.isArray(folders)
        ? folders.filter((f): f is EditProjectFolder =>
            !!f && typeof f === 'object' && typeof (f as EditProjectFolder).id === 'string' && typeof (f as EditProjectFolder).name === 'string')
            .map(f => ({ id: f.id, name: f.name }))
        : [];
    if (list.length === 0) return null;
    const projects: Record<string, string> = {};
    if (map && typeof map === 'object') {
        for (const [p, f] of Object.entries(map as Record<string, unknown>)) {
            if (typeof f === 'string') projects[p] = f;
        }
    }
    return { folders: list, projects };
}

/** The selection kept after a new list: a folder that is gone falls back to "all" */
export function keptSelection(selected: string, folders: EditProjectFolder[]): string {
    if (selected === 'all' || selected === 'none') return selected;
    return folders.some(f => f.id === selected) ? selected : 'all';
}

/** The folder that appeared between two lists (the one just created), if exactly one did */
export function addedFolderId(before: EditProjectFolder[], after: EditProjectFolder[]): string | null {
    const old = new Set(before.map(f => f.id));
    const added = after.filter(f => !old.has(f.id));
    return added.length === 1 ? added[0].id : null;
}

/** The projects shown for a selection: all, those without a folder, or those of one folder */
export function projectsInFolder(projects: EditProjectSummary[], selected: string): EditProjectSummary[] {
    if (selected === 'all') return projects;
    if (selected === 'none') return projects.filter(p => !p.folderId);
    return projects.filter(p => p.folderId === selected);
}
