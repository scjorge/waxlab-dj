// The Edit (DAW) screen as one shared object, built from its parts in ./edit*. Parts call each other
// through `d` (the finished editor), so the order below only matters for state, which comes first.
// The view creates it once (`provideEditor`); its child components use `useEditor()`.
import { inject, InjectionKey, provide } from 'vue';
import { createEditState, type EditState } from './editState';
import { createEditAudio, type EditAudio } from './editAudio';
import { createEditPlayback, type EditPlayback } from './editPlayback';
import { createEditClips, type EditClips } from './editClips';
import { createEditStems, type EditStems } from './editStems';
import { createEditJoin, type EditJoin } from './editJoin';
import { createEditSidebar, type EditSidebar } from './editSidebar';
import { createEditScroll, type EditScroll } from './editScroll';
import { createEditInput, type EditInput } from './editInput';
import { createEditRender, type EditRender } from './editRender';
import { createEditProjects, type EditProjects } from './editProjects';
import { createEditKeys, type EditKeys } from './editKeys';
import { createEditLifecycle } from './editLifecycle';

export type Editor = EditState & EditAudio & EditPlayback & EditClips & EditStems & EditJoin & EditSidebar & EditScroll & EditInput & EditRender & EditProjects & EditKeys;

function createEditor(): Editor {
    const d = {} as Editor;
    Object.assign(d, createEditState(d));
    Object.assign(d, createEditAudio(d));
    Object.assign(d, createEditPlayback(d));
    Object.assign(d, createEditClips(d));
    Object.assign(d, createEditStems(d));
    Object.assign(d, createEditJoin(d));
    Object.assign(d, createEditSidebar(d));
    Object.assign(d, createEditScroll(d));
    Object.assign(d, createEditInput(d));
    Object.assign(d, createEditRender(d));
    Object.assign(d, createEditProjects(d));
    Object.assign(d, createEditKeys(d));
    createEditLifecycle(d);
    return d;
}

const KEY: InjectionKey<Editor> = Symbol('editor');

export function provideEditor(): Editor {
    const editor = createEditor();
    provide(KEY, editor);
    return editor;
}

export function useEditor(): Editor {
    const editor = inject(KEY);
    if (!editor) throw new Error('useEditor() needs provideEditor() in the Edit view');
    return editor;
}
