// Edit export options (spec docs/specs/edit-export-options.md): the dialog's state, restored from
// and saved to the settings, so the last options used survive a restart.
import { ref } from 'vue';
import type { ExportOptions, RenderTargets } from '../generated/protocol';
import { cleanOptions, defaultOptions, rememberable, RENDER_TARGETS } from '../logic/exportOptions';
import { saveSettings, settings } from './settings';

export const exportOptions = ref<ExportOptions>(defaultOptions());
export const renderTargets = ref<RenderTargets>('master');
/** Progress of the running export, 0 to 1 */
export const renderProgress = ref(0);

/** Take the saved options, with the tags that name this export (the dialog opens: the settings
 *  may have loaded since the last time) */
export function loadExportOptions(tags: { title?: string; bpm?: string; key?: string }) {
    const saved = cleanOptions(settings.value.editExport);
    exportOptions.value = {
        ...saved,
        tags: { ...saved.tags, title: tags.title || null, bpm: tags.bpm || null, key: tags.key || null },
    };
    const t = settings.value.editExportTargets as RenderTargets;
    renderTargets.value = RENDER_TARGETS.includes(t) ? t : 'master';
}

/** Save the options of an export that starts */
export function rememberExportOptions() {
    settings.value.editExport = rememberable(exportOptions.value);
    settings.value.editExportTargets = renderTargets.value;
    saveSettings(false);
}
