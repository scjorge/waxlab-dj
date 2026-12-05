// Favorite folders of the explorer (stored in the Quick Tag settings).
import { computed } from 'vue';
import { get1t } from '../../scripts/onetagger';
import { normalizePath } from '../../logic/explorerPaths';

export function useFavorites() {
    const $1t = get1t();
    const favorites = computed<string[]>(() => {
        if (!Array.isArray($1t.settings.value.quickTag.favoriteFolders)) {
            $1t.settings.value.quickTag.favoriteFolders = [];
        }
        return $1t.settings.value.quickTag.favoriteFolders;
    });

    function isFavorite(p?: string): boolean {
        if (!p) return false;
        const norm = normalizePath(p);
        return favorites.value.some(f => normalizePath(f) === norm);
    }

    function toggleFavorite(p?: string) {
        if (!p) return;
        const list = favorites.value;
        const norm = normalizePath(p);
        const idx = list.findIndex(f => normalizePath(f) === norm);
        if (idx >= 0) list.splice(idx, 1);
        else list.push(p);
        $1t.saveSettings(false);
    }

    return { favorites, isFavorite, toggleFavorite };
}
