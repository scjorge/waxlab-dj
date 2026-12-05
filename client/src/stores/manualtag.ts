// Manual tagging (6.1)
import { ref, type Ref } from 'vue';
import { ManualTag } from '../scripts/manualtag';
import { storeEvents } from './connection';

export const manualTag: Ref<ManualTag> = ref(new ManualTag());

export function registerManualTagEvents() {
    storeEvents.on('manualTagApplied', (json) => {
        manualTag.value._resolveSaving!(json);
    });
}
