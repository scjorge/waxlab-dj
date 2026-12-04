import { Notify } from 'quasar';
import { get1t } from './onetagger';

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

/** Let the user choose a cover image with the native picker. Formats other than JPEG/PNG are
 *  converted to JPEG, since DJ software and most players only read those from tags. */
export async function pickCoverImage(): Promise<PickedCover | null> {
    const res = await get1t().pickImageFile();
    if (res.error) {
        Notify.create({ message: res.error, color: 'negative', position: 'top-right', timeout: 4000 });
        return null;
    }
    if (!res.data) return null;
    let dataUrl = res.data;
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
        Notify.create({ message: e?.message ?? String(e), color: 'negative', position: 'top-right', timeout: 4000 });
        return null;
    }
}
