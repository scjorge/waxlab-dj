<!-- The steps of a standardize profile, in their fixed order: each one on or off, and the tool
     profile it runs with (Repair has none) -->
<template>
<div class='wl-stack-sm'>
    <div class='text-caption text-grey-5'>{{ t('std.stepsHint') }}</div>
    <div v-for='(tool, i) in STEP_ORDER' :key='tool' class='std-step' :data-test='`std-step-${tool}`'>
        <span class='std-step__n text-caption text-grey-5 monospace'>{{ i + 1 }}</span>
        <q-toggle
            :model-value='isOn(profile, tool)'
            :label='t(`std.step.${tool}`)'
            color='primary' dense class='std-step__toggle'
            :disable='tool !== "repair" && tools[tool].length === 0'
            :data-test='`std-toggle-${tool}`'
            @update:model-value='(on: boolean) => toggle(tool, on)'
        />
        <div v-if='tool === "repair"' class='text-caption text-grey-5 ellipsis'>{{ t('std.repairHint') }}</div>
        <q-select
            v-else
            :model-value='profile[tool]'
            :options='tools[tool].map(p => p.name)'
            :disable='profile[tool] === null'
            :label='t("std.toolProfile")'
            dense outlined dark options-dark
            :data-test='`std-profile-${tool}`'
            @update:model-value='(name: string) => emit("change", { ...profile, [tool]: name })'
        />
    </div>
</div>
</template>

<script lang='ts' setup>
import { STEP_ORDER, isOn, type StandardizeProfile, type StepTool, type ToolProfiles } from '../../logic/standardize';
import { useI18n } from '../../scripts/i18n';

const props = defineProps<{ profile: StandardizeProfile; tools: ToolProfiles }>();
const emit = defineEmits<{ (e: 'change', p: StandardizeProfile): void }>();
const { t } = useI18n();

/** On: Repair just turns on; another step takes the tool's first profile */
function toggle(tool: StepTool, on: boolean) {
    if (tool === 'repair') emit('change', { ...props.profile, repair: on });
    else emit('change', { ...props.profile, [tool]: on ? (props.tools[tool][0]?.name ?? null) : null });
}
</script>

<style scoped>
/* Number, toggle, then the profile picker taking the rest: the rows line up as a table */
.std-step {
    display: grid; grid-template-columns: var(--space-5) minmax(0, 9rem) minmax(0, 1fr);
    align-items: center; gap: var(--form-gap);
}
.std-step__toggle { min-width: 0; }
</style>
