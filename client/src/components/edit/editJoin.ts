// Join the selected clips of each track into one (spec docs/specs/edit-join-clips.md). Pieces of a
// file side by side join back at once; anything else is rendered by the backend, one track at a
// time (renders run one at a time). The timeline changes only when every render is done, in one
// undo step, and only if the clips were not changed meanwhile.
import { computed, ref } from 'vue';
import type { EventOf } from '../../scripts/protocol';
import { backendError } from '../../scripts/i18n';
import { notify } from '../../scripts/notify';
import { send } from '../../stores/connection';
import { renderProgress } from '../../stores/editExport';
import { DawClip, uid } from '../../logic/editModel';
import { audibleState, joinedClip, joinedPieces, joinGroups, joinRenderClips, joinsWithoutRender } from '../../logic/editJoin';
import type { EditState } from './editState';
import type { EditorLinks } from './links';

/** One track's join: its clips as they were, and the clip replacing them once known */
interface JoinItem {
    group: DawClip[];
    before: string;
    joined?: DawClip;
    joinId?: string;
    dry?: boolean;
}

export function createEditJoin(d: EditState & EditorLinks) {
    const { clips, selectedClipIds, pushHistory, exporting, currentProjectId, t } = d;

    const joining = ref(false);
    let items: JoinItem[] = [];

    const canJoin = computed(() => !joining.value && !exporting.value
        && joinGroups(clips.value, selectedClipIds.value).length > 0);

    function joinSelectedClips() {
        if (!canJoin.value) return;
        items = joinGroups(clips.value, selectedClipIds.value).map(group => ({
            group,
            before: audibleState(group),
            joined: joinsWithoutRender(group) ? joinedPieces(group) : undefined,
        }));
        renderNext();
    }

    /** Send the next render, or replace the clips when none is left */
    function renderNext() {
        const item = items.find(i => !i.joined);
        if (!item) {
            finish();
            return;
        }
        const { dry, clips: toRender } = joinRenderClips(item.group);
        item.dry = dry;
        item.joinId = uid('join');
        joining.value = true;
        renderProgress.value = 0;
        send('editJoinClips', {
            joinId: item.joinId,
            projectId: currentProjectId.value ?? null,
            name: item.group[0].name,
            clips: toRender,
        });
    }

    async function onJoinDone(json: EventOf<'editJoinDone'>) {
        const item = items.find(i => i.joinId === json.joinId);
        if (!item) return;
        const o = json.outcome;
        if (o.status !== 'ok') {
            stopWith(o.status === 'cancelled'
                ? t('edit.join.stopped')
                : t('edit.join.failed', { error: backendError(o) }), o.status === 'cancelled' ? 'warning' : 'error');
            return;
        }
        try {
            const buf = await d.decodePath(o.outputPath);
            item.joined = joinedClip(item.group, item.dry ?? false, { id: uid('clip'), path: o.outputPath, duration: buf.duration });
        } catch (e: any) {
            stopWith(t('edit.join.failed', { error: e?.message || String(e) }), 'error');
            return;
        }
        renderNext();
    }

    function stopWith(message: string, tone: 'warning' | 'error') {
        joining.value = false;
        items = [];
        notify(message, { tone, timeout: 5000 });
    }

    /** Every clip of every join is still as it was: an edit made while rendering wins */
    function unchanged(done: JoinItem[]): boolean {
        return done.every(i => audibleState(i.group.map(c => clips.value.find(x => x.id === c.id))) === i.before);
    }

    function finish() {
        const done = items;
        const rendered = joining.value;
        joining.value = false;
        items = [];
        if (!unchanged(done)) {
            notify(t('edit.join.changed'), { tone: 'warning', timeout: 5000 });
            return;
        }
        pushHistory();
        const gone = new Set(done.flatMap(i => i.group.map(c => c.id)));
        const joined = done.flatMap(i => (i.joined ? [i.joined] : []));
        clips.value = [...clips.value.filter(c => !gone.has(c.id)), ...joined];
        selectedClipIds.value = joined.map(c => c.id);
        d.draw();
        d.restartIfPlaying();
        d.scheduleAutoSave();
        if (rendered) notify(t('edit.join.done'), { tone: 'success', timeout: 2500 });
    }

    /** Stop the running join render: the timeline stays as it was */
    function stopJoin() {
        send('editStopRender');
    }

    return { joining, canJoin, joinSelectedClips, stopJoin, onJoinDone };
}
export type EditJoin = ReturnType<typeof createEditJoin>;
