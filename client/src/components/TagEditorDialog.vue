<template>
<!-- Tag editor for one file, opened from Quick Tag -->
<q-dialog :model-value='!!path' @update:model-value='(v: boolean) => { if (!v) close(); }' :persistent='changes.length > 0' @escape-key='close'>
    <q-card class='te-dialog column no-wrap' @keydown='onKeyDown'>
        <!-- Header -->
        <div class='row items-center no-wrap q-px-md q-py-sm te-dialog-header'>
            <q-icon name='mdi-pencil' color='primary' class='q-mr-sm'></q-icon>
            <div class='col ellipsis text-subtitle1 text-weight-medium text-grey-3'>{{file?.filename ?? t('tagEditor.loading')}}</div>
            <q-badge v-if='changes.length' color='primary' text-color='black' class='q-mx-sm'>{{ t('tagEditor.unsaved') }}</q-badge>
            <q-btn flat round dense icon='mdi-close' @click='close'></q-btn>
        </div>

        <!-- Loading -->
        <div v-if='!file' class='col row flex-center q-pa-xl'>
            <q-circular-progress indeterminate color='primary' size='48px'></q-circular-progress>
        </div>

        <!-- Tags -->
        <div v-if='file' class='col scroll q-px-md q-pb-md'>
            <div class='q-mt-md'>
                <div v-for='(tag, i) in Object.keys(file.tags)' :key='i' class='row q-my-sm'>
                    <div class='col-3 text-body2 text-uppercase text-primary text-weight-medium q-mt-sm q-pr-xs' style='text-overflow: ellipsis; overflow: hidden;'>

                        <span v-if='ABSTRACTIONS[tag]'><span class='text-uppercase text-primary text-weight-medium'>{{ABSTRACTIONS[tag]}} </span><span class="text-grey-4 monospace text-caption">&#x2008;{{tag}}</span></span>
                        <span v-if='!ABSTRACTIONS[tag]'>{{tag}}</span>
                    </div>


                    <q-input
                        v-model='file.tags[tag]'
                        filled
                        dense
                        class='col-8'
                        @change='onChange(tag)'
                    ></q-input>

                    <div class='col-1 q-pl-md q-pt-xs'>
                        <q-btn round dense flat @click='removeTag(tag)'>
                            <q-icon name='mdi-delete' class='text-red'></q-icon>
                        </q-btn>
                    </div>
                </div>
            </div>
            <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 40px;"' inset color="dark"/>

            <!-- Add new tag -->
            <div class='row q-mt-lg' style='margin-top: 40px;'>
                <div class='col-3 q-pt-sm text-weight-medium text-grey-4 text-body2'>{{ t('tagEditor.addTextTag') }}</div>
                <TagField tageditor class='col-8' dense :format='tagFormat!' @update:model-value='newTag = $event'></TagField>
                <div class='col-1 q-pl-md q-pt-xs'>
                    <q-btn round dense flat @click='addNewTag'>
                        <q-icon name='mdi-plus' class='text-primary'></q-icon>
                    </q-btn>
                </div>
            </div>
            <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 20px; margin-bottom: 25px;"' inset color="dark"/>

            <!-- Album art -->
            <div class='text-uppercase text-primary text-weight-medium'>
                {{ t('tagEditor.albumArt') }}
                <q-btn round flat class='q-mb-xs q-ml-sm' @click='addAlbumArtDialog = true'>
                    <q-icon name='mdi-plus' color='primary'></q-icon>
                </q-btn>
            </div>
            <div class='text-grey-4 albumart-container text-center'>
                <div v-for='(image, i) in file.images' :key='"art"+i' class='q-mr-md'>
                    <TagEditorAlbumArt 
                        :image='image' 
                        @click='albumArt = image.data; showAlbumArt = true' 
                        @remove='removeArt(i)'
                        @replace='addAlbumArt'
                    ></TagEditorAlbumArt>
                </div>
            </div>

            <!-- ID3 specific tags -->
            <div v-if='file.id3'>
                <!-- Comments -->
                <div class='text-uppercase text-primary text-weight-medium'>
                    {{ t('tagEditor.comments') }} <span class="text-grey-4 monospace text-caption q-pl-xs">COMM</span>
                    <q-btn round flat class='q-mb-xs q-ml-sm' @click='addID3Comment'>
                        <q-icon name='mdi-plus' color='primary'></q-icon>
                    </q-btn>
                </div>
                <div>
                    <div v-for='(comment, i) in file.id3.comments' :key='"comm"+i' class='row q-py-sm'>
                        <q-input
                            filled
                            dense
                            :label='t("tagEditor.language")'
                            class='col-2'
                            v-model='file.id3.comments[i].lang'
                            maxlength='3'
                            @change='id3CommentsChange'
                        ></q-input>
                        <q-input
                            filled
                            dense
                            :label='t("tagEditor.description")'
                            class='col-4 q-pl-sm'
                            v-model='file.id3.comments[i].description'
                            @change='id3CommentsChange'
                        ></q-input>
                        <q-input
                            filled
                            dense
                            :label='t("tagEditor.text")'
                            class='col-5 q-pl-sm'
                            v-model='file.id3.comments[i].text'
                            @change='id3CommentsChange'
                        ></q-input>
                        <div class='col-1 q-pl-md q-pt-xs'>
                            <q-btn round dense flat @click='removeID3Comment(i)'>
                                <q-icon name='mdi-delete' class='text-red'></q-icon>
                            </q-btn>
                        </div>
                    </div>
                </div>

                <!-- Unsynchronized lyrics -->
                <div class='text-uppercase text-primary text-weight-medium'>
                    {{ t('tagEditor.lyrics') }} <span class="text-grey-4 monospace text-caption q-pl-xs">USLT</span>
                    <q-btn round flat class='q-mb-xs q-ml-sm' @click='addID3USLT'>
                        <q-icon name='mdi-plus' color='primary'></q-icon>
                    </q-btn>
                </div>
                <div>
                    <div v-for='(lyric, i) in file.id3.unsync_lyrics' :key='"uslt"+i' class='q-py-sm'>
                        <div class='row'>
                            <q-input
                                filled
                                dense
                                :label='t("tagEditor.language")'
                                class='col-3'
                                v-model='file.id3.unsync_lyrics[i].lang'
                                maxlength='3'
                                @change='id3USLTChange'
                            ></q-input>
                            <q-input
                                filled
                                dense
                                :label='t("tagEditor.description")'
                                class='col-8 q-pl-md'
                                v-model='file.id3.unsync_lyrics[i].description'
                                @change='id3USLTChange'
                            ></q-input>
                            <div class='col-1 q-pl-md q-pt-xs'>
                                <q-btn round dense flat @click='removeID3USLT(i)'>
                                    <q-icon name='mdi-delete' class='text-red'></q-icon>
                                </q-btn>
                            </div>
                        </div>
                        <q-input
                            filled
                            dense
                            :label='t("tagEditor.text")'
                            v-model='file.id3.unsync_lyrics[i].text'
                            type='textarea'
                            class='q-pt-sm q-pb-sm'
                            @change='id3USLTChange'
                        ></q-input>
                    </div>
                </div>

                <!-- Popularimeter -->
                <div>
                    <div class='text-uppercase text-primary text-weight-medium'>
                        {{ t('tagEditor.popularimeter') }} <span class="text-grey-4 monospace text-caption q-pl-xs">POPM</span>
                        <q-btn v-if='!file.id3.popularimeter' round flat class='q-mb-xs q-ml-sm' @click='addPOPM'>
                            <q-icon name='mdi-plus' color='primary'></q-icon>
                        </q-btn>
                    </div>
                    <div v-if='file.id3.popularimeter' class='row q-py-sm'>
                        <q-input
                            filled
                            dense
                            :label='t("tagEditor.email")'
                            class='col-4'
                            v-model='file.id3.popularimeter.email'
                            @change='id3POPMChange'
                        ></q-input>
                        <q-input
                            filled
                            dense
                            type='number'
                            :label='t("tagEditor.playCount")'
                            class='col-3 q-pl-sm'
                            v-model='file.id3.popularimeter.counter'
                            maxlength='9'
                            @change='id3POPMChange'
                        ></q-input>
                        <div class='col-4 q-pl-md'>
                            <q-slider
                                :min='0'
                                :max='255'
                                label
                                label-text-color='black'
                                :label-value='POPMLabel'
                                v-model='file.id3.popularimeter.rating'
                                @change='id3POPMChange'
                            ></q-slider>
                        </div>
                        <div class='col-1 q-pl-md q-pt-xs'>
                            <q-btn round dense flat @click='removePOPM'>
                                <q-icon name='mdi-delete' class='text-red'></q-icon>
                            </q-btn>
                        </div>
                    </div>
                </div>
                <q-separator class='q-mx-auto' :style='"max-width: 513px; margin-top: 32px; margin-bottom: 25px;"' inset color="dark"/>

                <!-- ID3v2.4 -->
                <div class='q-mt-lg text-center'>
                    <div class='text-subtitle2 text-bold text-primary custom-margin'>
                        {{ t('tagEditor.options') }}
                    </div>
                </div>
                <div class='column flex-center'>
                    <q-toggle :label='t("tagEditor.useId3v24")' left-label style='width: 160px;' class='justify-between' v-model='id3v24'></q-toggle>
                </div>
            </div>
        </div>

        <!-- Save -->
        <div v-if='file' class='row justify-end items-center q-px-md q-py-sm te-dialog-footer'>
            <span class='text-caption text-grey-6 q-mr-auto'>{{ t('tagEditor.saveHint', { key: isMac ? '⌘' : 'Ctrl' }) }}</span>
            <q-btn flat color='grey-4' :label='t("common.close")' class='q-mr-sm' @click='close'></q-btn>
            <q-btn unelevated color='primary' text-color='black' class='text-weight-medium q-mr-sm' :label='t("common.save")' @click='save()'></q-btn>
            <q-btn unelevated color='primary' text-color='black' class='text-weight-medium' :label='t("tagEditor.saveClose")' @click='save(true)'></q-btn>
        </div>
    </q-card>

    <!-- Album art dialog -->
    <q-dialog v-model='showAlbumArt' @hide='albumArt = null'>
        <q-img :src='albumArt' style='max-width: 50%;'></q-img>
    </q-dialog>

    <!-- Add album art dialog -->
    <q-dialog v-model='addAlbumArtDialog'>
        <AddAlbumArt :types='albumArtTypes' @close='addAlbumArtDialog = false' @save='addAlbumArt'></AddAlbumArt>
    </q-dialog>
</q-dialog>
</template>

<script lang='ts' setup>
import TagField from './TagField.vue';
import AddAlbumArt from './AddAlbumArt.vue';
import TagEditorAlbumArt from './TagEditorAlbumArt.vue';
import { ABSTRACTIONS } from '../scripts/tags';
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useServerEvents } from '../scripts/events';
import { useQuasar } from 'quasar';
import { useI18n } from '../scripts/i18n';

const props = defineProps<{ path?: string }>();
/// saved: tags were written, the track should be reloaded
const emit = defineEmits<{ exit: [saved: boolean] }>();

const $1t = get1t();
const $q = useQuasar();
const { t } = useI18n();
const isMac = computed(() => $1t.info.value.os == 'macos');
const file = ref<any>(undefined);
const changes = ref<any[]>([]);
const newTag = ref<any>(undefined);
const albumArt = ref<any>(undefined);
const showAlbumArt = ref(false);
const addAlbumArtDialog = ref(false);
const id3v24 = ref(false);
let saved = false;
let closeAfterSave = false;

watch(() => props.path, (path) => {
    file.value = undefined;
    changes.value = [];
    saved = false;
    closeAfterSave = false;
    if (!path) {
        if ($1t.tagEditorSave === saveShortcut) $1t.tagEditorSave = null;
        return;
    }
    $1t.tagEditorSave = saveShortcut;
    $1t.send('tagEditorLoad', { path });
}, { immediate: true });

// Several screens hold a tag editor; only the open one (with a path) takes the answers
useServerEvents('tagEditor', (e) => {
    if (props.path) wsCallback(e);
});
onBeforeUnmount(() => {
    if ($1t.tagEditorSave === saveShortcut) $1t.tagEditorSave = null;
});

/*
    Text Tags
*/

// Delete tag
function removeTag(tag: string) {
    delete file.value.tags[tag];
    changes.value.push({
        type: 'remove',
        tag: tag
    })
}

// Create new tag
function addNewTag() {
    if (!newTag.value) return;
    if (file.value.tags[newTag.value]) {
        $q.notify({
            message: t('tagEditor.exists'),
            timeout: 2000,
            position: 'top-right'
        });
        return;
    }
    // Remove removal of tag
    let i = changes.value.findIndex((c) => c.type == 'remove' && c.tag == newTag.value);
    if (i > -1) changes.value.splice(i, 1);

    file.value.tags[newTag.value] = '';
    changes.value.push({
        type: 'raw',
        tag: newTag.value,
        value: []
    });
}

function onChange(tag: string) {
    let value = file.value.tags[tag]
    // Split only for tags, MP3 write to single tag as id3 separator
    if (file.value.format != 'mp3') {
        value = value.split(',');
    } else {
        value = [value];
    }
    // Generate change
    let index = changes.value.findIndex((c) => c.tag == tag);
    if (index != -1) {
        changes.value[index].value = value; 
    } else {
        changes.value.push({
            type: 'raw',
            tag: tag,
            value: value
        });
    }
}

/*
    Album Art
*/

// Add new album art
function addAlbumArt(data: any) {
    // Find old image
    file.value.images = file.value.images.filter((i: any) => i.kind != data.kind);
    changes.value = changes.value.filter((c) => c.type != 'addPictureBase64' || c.kind != data.kind);

    // Add
    changes.value.push({
        type: 'addPictureBase64',
        mime: data.mime,
        data: data.data,
        kind: data.kind,
        description: data.description
    });
    data.data = `data:${data.mime};base64,${data.data}`;
    file.value.images.push(data);
}

// Delete album art
function removeArt(i: number) {
    let kind = file.value.images[i].kind;
    file.value.images.splice(i, 1);
    //Remove newly added image
    let index = changes.value.findIndex((c) => c.type == "addPictureBase64" && c.kind == kind);
    if (index != -1) {
        changes.value.splice(index, 1);
        return;
    }
    changes.value.push({
        type: 'removePicture',
        kind
    });
}

/*
    ID3 Comments
*/

// Generate new change for ID3 comments
function id3CommentsChange() {
    let i = changes.value.findIndex((c) => c.type == 'id3Comments');
    if (i > -1) {
        changes.value.splice(i, 1);
    }
    changes.value.push({
        type: 'id3Comments',
        comments: file.value.id3.comments
    });
}

function addID3Comment() {
    file.value.id3.comments.push({
        lang: "eng",
        description: "",
        text: ""
    });
    id3CommentsChange();
}

function removeID3Comment(i: number) {
    file.value.id3.comments.splice(i, 1);
    id3CommentsChange();
}


/*
    ID3 Unsynchronized lyrics
*/
function id3USLTChange() {
    let i = changes.value.findIndex((c) => c.type == 'id3UnsynchronizedLyrics');
    if (i > -1) changes.value.splice(i, 1);
    changes.value.push({
        type: 'id3UnsynchronizedLyrics',
        lyrics: file.value.id3.unsync_lyrics
    });
}
function removeID3USLT(i: number) {
    file.value.id3.unsync_lyrics.splice(i, 1);
    id3USLTChange();
}
function addID3USLT() {
    file.value.id3.unsync_lyrics.push({
        lang: 'eng',
        description: '',
        text: ''
    });
    id3USLTChange();
}

/*
    ID3 Popularimeter
*/

function id3POPMChange() {
    // Remove existing popm changes
    let i = changes.value.findIndex((c) => c.type == 'id3Popularimeter');
    if (i > -1) changes.value.splice(i, 1);
    i = changes.value.findIndex((c) => c.type == "remove" && c.tag == "POPM");
    if (i > -1) changes.value.splice(i, 1);
    // Add new changes
    if (file.value.id3.popularimeter) {
        file.value.id3.popularimeter.counter = parseInt(file.value.id3.popularimeter.counter.toString());
        changes.value.push({
            type: 'id3Popularimeter',
            popm: file.value.id3.popularimeter
        });
    } else {
        changes.value.push({
            type: 'remove',
            tag: 'POPM'
        });
    }
}
function addPOPM() {
    file.value.id3.popularimeter = {
        email: "no@email",
        rating: 0,
        counter: 0
    }
    id3POPMChange();
}
function removePOPM() {
    file.value.id3.popularimeter = null;
    id3POPMChange();
}


/*
    Saving and backend
*/

// Save to file
function save(close = false) {
    if (!file.value || !changes.value.length) {
        if (close) emit('exit', saved);
        return;
    }
    closeAfterSave = close;
    $1t.send('tagEditorSave', {
        changes: {
            path: file.value.path, 
            changes: changes.value,
            separators: {id3: ', ', vorbis: null, mp4: ', '},
            id3v24: id3v24.value
        }
    });
    changes.value = [];
}

/// Ask before dropping unsaved changes
function close() {
    if (!changes.value.length) {
        emit('exit', saved);
        return;
    }
    $q.dialog({
        title: t('tagEditor.unsaved'),
        message: t('tagEditor.unsavedMessage'),
        ok: { label: t('common.save'), color: 'primary', textColor: 'black' },
        cancel: { label: t('tagEditor.discard'), color: 'red', flat: true },
        persistent: true,
    }).onOk(() => save(true)).onCancel(() => emit('exit', saved));
}

function onKeyDown(e: KeyboardEvent) {
    if (e.code == 'KeyS' && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        e.stopPropagation();
        // Inputs register their change on blur
        (document.activeElement as HTMLElement | null)?.blur();
        setTimeout(() => save(), 0);
    }
}

// Websocket callback
function wsCallback(e: any) {
    switch (e.action) {
        case 'tagEditorLoad':
            file.value = e.data;
            break;
        case 'tagEditorSave':
            saved = true;
            $q.notify({
                message: t('tagEditor.written'),
                timeout: 4000,
                position: 'top-right'
            });
            if (closeAfterSave) emit('exit', true);
            break;
    }
}

/// Ctrl/Cmd + S outside of an input
function saveShortcut() {
    save();
}

const tagFormat = computed(() => {
    if (!file.value) return null;
    if (file.value.format == 'flac' || file.value.format == 'ogg') return 'vorbis';
    if (file.value.format == 'mp4') return 'mp4';
    return 'id3';
});

// Filter used types
const albumArtTypes = computed(() => {
    let types = ["CoverFront", "CoverBack", "Other", "Artist", "Icon", "OtherIcon", 
        "Leaflet", "Media", "LeadArtist", "Conductor", "Band", "Composer", "Lyricist", 
        "RecordingLocation", "DuringRecording", "DuringPerformance", "ScreenCapture", 
        "BrightFish", "Illustration", "BandLogo", "PublisherLogo"];
    if (!file.value) return types;
    return types.filter((t) => file.value.images.find((i: any) => i.kind == t) ? false : true);
});

const POPMLabel = computed(() => {
    let v = file.value.id3.popularimeter.rating;
    let stars = Math.ceil(v / 51);
    if (stars == 0) stars = 1;
    return `${v} (${stars}⭐)`;
});
</script>

<style lang='scss'>
.te-dialog {
    width: 820px;
    max-width: 90vw !important;
    height: 85vh;
    max-height: 85vh !important;
}

.te-dialog-header {
    border-bottom: 1px solid #ffffff14;
}

.te-dialog-footer {
    border-top: 1px solid #ffffff14;
}

.albumart-container {
    display: flex;
    flex-wrap: wrap;
}
</style>
