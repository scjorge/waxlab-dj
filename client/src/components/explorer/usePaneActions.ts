// Actions on one explorer pane, shared by the pane, its context menu and its shortcuts.
import { computed } from 'vue';
import { useQuasar } from 'quasar';
import { useRouter } from 'vue-router';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';
import { ExplorerEntry, explorerState, getActiveTab } from '../../scripts/explorer';
import { normalizePath } from '../../logic/explorerPaths';

export type PaneId = 'left' | 'right';

/** Ask before deleting a pane's selection (to the trash, or for good); nothing is deleted
 *  until the user confirms. Call in a component's setup. */
export function useDeleteConfirm() {
    const $1t = get1t();
    const $q = useQuasar();
    const { t } = useI18n();
    return function askDelete(paneId: PaneId, permanent: boolean) {
        const paths = [...getActiveTab(paneId).selected];
        const count = paths.length;
        if (!count) return;
        $q.dialog({
            title: permanent ? t('exp.deletePermanent') : t('exp.moveToTrash'),
            message: permanent
                ? t('exp.confirmDeletePermanent', { count })
                : t('exp.confirmDeleteTrash', { count }),
            cancel: { color: 'grey-5', flat: true },
            ok: { color: permanent ? 'red' : 'primary', flat: true, label: t('common.delete') },
        }).onOk(() => {
            $1t.explorer.deletePaths(paths, permanent, paneId);
        });
    };
}

export function usePaneActions(props: { paneId: PaneId; compact?: boolean }) {
    const $1t = get1t();
    const $q = useQuasar();
    const router = useRouter();
    const { t } = useI18n();

    const pane = computed(() => explorerState.value.panes[props.paneId]);
    const activeTab = computed(() => getActiveTab(props.paneId));

    // Set lookup: with "select all" on a big folder, includes() made every visible row O(n)
    const selectedSet = computed(() => new Set(activeTab.value.selected));
    function isSelected(path: string): boolean {
        return selectedSet.value.has(path);
    }

    function ensureSelected(path: string) {
        if (!isSelected(path)) {
            activeTab.value.selected = [path];
        }
    }

    function playTrack(path: string) {
        $1t.player.value.loadTrack(path);
        setTimeout(() => $1t.player.value.play(), 150);
    }

    function openInQuickTag(path: string, isDir = false) {
        if (!path) return;
        $1t.settings.value.path = path;
        $1t.quickTag.value.loadedPath = path;
        $1t.saveSettings(false);
        $1t.loadQuickTag();
        if (isDir) {
            const normTarget = normalizePath(path);
            if (normalizePath(activeTab.value.path) !== normTarget) {
                $1t.explorer.openInActiveTab(props.paneId, path);
            }
            if (!props.compact && props.paneId !== 'left') {
                const leftTab = getActiveTab('left');
                if (normalizePath(leftTab.path) !== normTarget) {
                    $1t.explorer.openInActiveTab('left', path);
                }
            }
        }
        if (!props.compact) {
            try { localStorage.setItem('waxlab_qt_browser_mode', 'explorer'); } catch { /* storage unavailable */ }
            router.push('/tag');
        }
    }

    function openEntry(item: ExplorerEntry) {
        if (item.dir) {
            $1t.explorer.openInActiveTab(props.paneId, item.path);
        } else if (item.isAudio) {
            playTrack(item.path);
        } else if (item.playlist) {
            openInQuickTag(item.path, false);
        }
    }

    function promptNewFolder() {
        $q.dialog({
            title: t('exp.newFolder'),
            message: t('exp.newFolderPrompt'),
            prompt: { model: '', type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
            ok: { color: 'primary', flat: true },
            cancel: { color: 'grey-5', flat: true },
            persistent: false,
        }).onOk((name: string) => {
            $1t.explorer.createDir(activeTab.value.path, name, props.paneId);
        });
    }

    function promptRename(path?: string) {
        if (!path) return;
        const currentName = path.split(/[/\\]/).pop() || '';
        $q.dialog({
            title: t('exp.rename'),
            prompt: { model: currentName, type: 'text', color: 'primary', isValid: val => val.trim().length > 0 },
            ok: { color: 'primary', flat: true },
            cancel: { color: 'grey-5', flat: true },
        }).onOk((newName: string) => {
            $1t.explorer.renamePath(path, newName, props.paneId);
        });
    }

    const askDelete = useDeleteConfirm();
    function confirmDelete(permanent: boolean) {
        askDelete(props.paneId, permanent);
    }

    return {
        pane, activeTab, isSelected, ensureSelected, playTrack, openInQuickTag, openEntry,
        promptNewFolder, promptRename, confirmDelete,
    };
}
