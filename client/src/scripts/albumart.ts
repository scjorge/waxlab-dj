import { Notify } from 'quasar';
import { ref } from 'vue';
import { translateError } from './i18n';

export interface PickedCover {
    /** base64 without the data: prefix */
    data: string;
    mime: string;
    width: number;
    height: number;
    /** full data URL, for previews */
    dataUrl: string;
}

function loadImage(src: string): Promise<HTMLImageElement> {
    return new Promise((resolve, reject) => {
        const img = new Image();
        img.onload = () => resolve(img);
        img.onerror = () => reject(new Error('Não foi possível ler a imagem'));
        img.src = src;
    });
}

/** State of the in-app image picker dialog (ImagePickerDialog.vue, mounted in App.vue). */
export const imagePicker = ref<{ open: boolean; resolve?: (dataUrl: string | null) => void }>({ open: false });

/** Open the in-app image picker (WaxLab explorer); resolves with a data URL, or null if cancelled. */
function openImagePicker(): Promise<string | null> {
    imagePicker.value.resolve?.(null);
    return new Promise((resolve) => {
        imagePicker.value = { open: true, resolve };
    });
}

/** Let the user choose a cover image with the in-app explorer. Formats other than JPEG/PNG are
 *  converted to JPEG, since DJ software and most players only read those from tags. */
export async function pickCoverImage(): Promise<PickedCover | null> {
    let dataUrl = await openImagePicker();
    if (!dataUrl) return null;
    try {
        let img = await loadImage(dataUrl);
        let mime = dataUrl.substring(5, dataUrl.indexOf(';'));
        if (mime !== 'image/jpeg' && mime !== 'image/png') {
            const canvas = document.createElement('canvas');
            canvas.width = img.naturalWidth;
            canvas.height = img.naturalHeight;
            const ctx = canvas.getContext('2d');
            if (!ctx) throw new Error('Não foi possível converter a imagem');
            ctx.fillStyle = '#fff';
            ctx.fillRect(0, 0, canvas.width, canvas.height);
            ctx.drawImage(img, 0, 0);
            dataUrl = canvas.toDataURL('image/jpeg', 0.92);
            canvas.width = 0;
            canvas.height = 0;
            mime = 'image/jpeg';
            img = await loadImage(dataUrl);
        }
        return {
            data: dataUrl.substring(dataUrl.indexOf('base64,') + 7).trim(),
            mime,
            width: img.naturalWidth,
            height: img.naturalHeight,
            dataUrl,
        };
    } catch (e: any) {
        Notify.create({ message: translateError(e?.message ?? e), color: 'negative', position: 'top-right', timeout: 4000 });
        return null;
    }
}
