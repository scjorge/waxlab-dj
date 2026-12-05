// The saved tracks follow files the user moved, renamed or deleted (pure, no stores).

const endsWithSep = (p: string) => p.endsWith('/') || p.endsWith('\\');
/** `dir` with its trailing separator (a Windows path keeps `\`) */
const asDirPrefix = (dir: string) => (endsWithSep(dir) ? dir : `${dir}${dir.includes('\\') ? '\\' : '/'}`);

/** New list of saved tracks after a file operation, or null when none of them changed */
export function followFileOp(savedTracks: string[], op: string, pairs: [string, string][], deleted: string[]): string[] | null {
    let changed = false;
    let next = savedTracks;
    if ((op === 'move' || op === 'rename') && pairs.length > 0) {
        next = savedTracks.map((saved) => {
            for (const [oldP, newP] of pairs) {
                if (saved === oldP) {
                    changed = true;
                    return newP;
                }
                const prefix = asDirPrefix(oldP);
                if (saved.startsWith(prefix)) {
                    changed = true;
                    return `${asDirPrefix(newP)}${saved.slice(prefix.length)}`;
                }
            }
            return saved;
        });
    } else if ((op === 'delete' || op === 'deletePermanent') && deleted.length > 0) {
        next = savedTracks.filter((saved) => {
            return !deleted.some((del) => {
                if (saved === del) return true;
                // R-040: a Windows folder is `C:\M\set`, its files `C:\M\set\…`
                return saved.startsWith(asDirPrefix(del));
            });
        });
        changed = next.length !== savedTracks.length;
    }
    return changed ? next : null;
}
