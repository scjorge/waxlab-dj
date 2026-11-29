<template>
    <q-menu touch-position context-menu class='no-menu-shadow'>
        <q-list>

            <!-- Tools submenu -->
            <q-item dense clickable>
                <q-item-section avatar>
                    <q-icon name='mdi-layers-triple-outline'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.batchActions') }}
                </q-item-section>
                <q-item-section side>
                    <q-icon name='mdi-chevron-right' size='xs' />
                </q-item-section>

                <q-menu anchor='top end' self='top start' class='no-menu-shadow'>
                    <q-list>
                        <q-item dense clickable v-close-popup='2' @click='emit("manual-tag")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-tag-multiple'></q-icon>
                            </q-item-section>
                            <q-item-section>Auto Tag</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("auto-rename")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-file-edit-outline'></q-icon>
                            </q-item-section>
                            <q-item-section>Auto Rename</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("loudness")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-volume-high'></q-icon>
                            </q-item-section>
                            <q-item-section>Loudness</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("convert")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-swap-horizontal'></q-icon>
                            </q-item-section>
                            <q-item-section>{{ t('nav.converter') }}</q-item-section>
                        </q-item>
                        <q-item dense clickable v-close-popup='2' @click='emit("analyzer")'>
                            <q-item-section avatar>
                                <q-icon name='mdi-sine-wave'></q-icon>
                            </q-item-section>
                            <q-item-section>{{ t('nav.analyzer') }}</q-item-section>
                        </q-item>
                    </q-list>
                </q-menu>
            </q-item>

            <!-- Edit tags -->
            <q-item dense clickable v-close-popup @click='emit("edit-tags")'>
                <q-item-section avatar>
                    <q-icon name='mdi-pencil'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.editTags') }}
                </q-item-section>
            </q-item>

            <!-- Open in Edit -->
            <q-item dense :clickable='!!$1t.editProjectId.value' :disable='!$1t.editProjectId.value' v-close-popup @click='$1t.editProjectId.value && openInEdit()'>
                <q-item-section avatar>
                    <q-icon name='mdi-content-cut'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.openEdit') }}
                </q-item-section>
            </q-item>

            <!-- View spectrogram -->
            <q-item dense clickable v-close-popup @click='emit("spectrogram")'>
                <q-item-section avatar>
                    <q-icon name='mdi-waveform'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.spectrogram') }}
                </q-item-section>
            </q-item>

            <!-- Show similar tracks -->
            <q-item dense clickable v-close-popup @click='emit("similar")'>
                <q-item-section avatar>
                    <q-icon name='mdi-creation' color='primary'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.showSimilar') }}
                </q-item-section>
            </q-item>

            <!-- Open file location -->
            <q-item dense clickable v-close-popup @click='openLocation'>
                <q-item-section avatar>
                    <q-icon name='mdi-folder-open-outline'></q-icon>
                </q-item-section>
                <q-item-section>
                    {{ t('qt.ctx.reveal') }}
                </q-item-section>
            </q-item>

            <q-separator class='q-my-xs' />

            <!-- Delete file -->
            <q-item dense clickable v-close-popup @click='deleteFile'>
                <q-item-section avatar>
                    <q-icon name='mdi-delete' color='red'></q-icon>
                </q-item-section>
                <q-item-section class='text-red'>
                    {{ t('qt.ctx.delete') }}
                </q-item-section>
            </q-item>


        </q-list>
    </q-menu>
</template>

<script lang='ts' setup>
import { toRefs } from 'vue';
import { useRouter } from 'vue-router';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { useQuasar } from 'quasar';

const emit = defineEmits(['manual-tag', 'auto-rename', 'loudness', 'convert', 'analyzer', 'edit-tags', 'spectrogram', 'similar']);
const props = defineProps({
    path: { type: String, required: true }
});
const { path } = toRefs(props);
const $1t = get1t();
const { t } = useI18n();
const $q = useQuasar();
const router = useRouter();

function openInEdit() {
    $1t.editPath.value = path.value;
    router.push('/edit');
}

function openLocation() {
    $1t.send('revealFile', { path: path.value });
}

// Delete file option
function deleteFile() {
    // Confirm dialog
    $q.dialog({
        title: t('qt.ctx.delete'),
        message: t('qt.ctx.deleteConfirm'),
        persistent: false,
        ok: {
            color: 'red'                        
        },
        cancel: {
            color: ''
        }
    }).onOk(() => {
        if ($1t.player.value.path == path.value)
            $1t.player.value.stop();
        $1t.send('deleteFiles', { paths: [path.value] });
        setTimeout(() => {
            $1t.quickTag.value.track.removeAll();
            $1t.loadQuickTag();
        }, 50);
    });
}

</script>

<style lang='scss'>
.no-menu-shadow {
    box-shadow: none !important;
    outline: solid 1px #ffffff69;
}
</style>