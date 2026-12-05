import { computed } from 'vue';
import { get1t } from './onetagger';
import { messages, type AppLocale } from '../i18n';

export type { AppLocale };

export const LOCALE_OPTIONS: { label: string; value: AppLocale }[] = [
    { label: 'English', value: 'en' },
    { label: 'Português (Brasil)', value: 'pt-BR' },
];

export function t(key: string, params?: Record<string, string | number>): string {
    const $1t = get1t();
    const locale: AppLocale = $1t.settings.value.language === 'pt-BR' ? 'pt-BR' : 'en';
    const dict = messages[locale] || messages.en;
    let str = dict[key] ?? messages.en[key] ?? key;
    if (params) {
        for (const [k, v] of Object.entries(params)) {
            str = str.replace(new RegExp(`\\{${k}\\}`, 'g'), String(v));
        }
    }
    return str;
}

/// An error event or file outcome from the backend: its code is translated when the interface
/// knows it (phase 5.2); otherwise the message goes through `translateError`
export function backendError(e: { message?: string; error?: string; code?: string; params?: Record<string, string> } | null | undefined): string {
    const raw = e?.message ?? e?.error ?? '';
    const code = e?.code;
    if (code && (messages.en['errors.' + code] !== undefined)) {
        const params = Object.fromEntries(Object.entries(e?.params ?? {}).filter(([, v]) => v !== ''));
        // a parameter the backend did not have (a bare OS error has no path) is left out
        return t('errors.' + code, params).replace(/\s*:?\s*\{\w+\}/g, '').replace(/\s*\(\s*\)/g, '').trim();
    }
    return translateError(raw);
}

export function translateError(raw: unknown): string {
    const msg = String(raw ?? '').trim();
    if (!msg) return t('common.error');
    const lower = msg.toLowerCase();

    if (lower.includes('missing template') || lower.includes('missing field `template`') || lower.includes("missing field 'template'")) {
        return t('err.missingTemplate');
    }
    if (lower.includes('missing field `path`') || lower.includes("missing field 'path'")) {
        return t('err.selectPathFirst');
    }
    if (lower.includes('invalid template')) {
        return t('err.invalidTemplate');
    }
    if (lower.includes('invalid path') || lower.includes('failed to open path')) {
        return t('err.invalidPath');
    }
    if (lower.includes('not a directory')) {
        return t('err.notADirectory');
    }
    if (lower.includes('unsupported playlist')) {
        return t('err.unsupportedPlaylist');
    }
    if (lower.includes('unsupported format') || lower.includes('unsupported audio format')) {
        return t('err.unsupportedFormat');
    }
    if (lower.includes('spotify unauthorized')) {
        return t('err.spotifyUnauthorized');
    }
    if (lower.includes('ffmpeg') && (lower.includes('not found') || lower.includes('missing'))) {
        return t('err.ffmpegNotFound');
    }
    if (lower.includes('no such file or directory') || lower.includes('cannot find the path') || lower.includes('cannot find the file') || lower.includes('enoent')) {
        return t('err.fileNotFound');
    }
    if (lower.includes('permission denied') || lower.includes('access is denied') || lower.includes('eacces')) {
        return t('err.permissionDenied');
    }
    if (lower.includes('websocket closed') || lower.includes('websocket error')) {
        return t('err.websocketClosed');
    }
    return msg;
}

/// Translated name of a track field / column id (falls back to the given label)
export function fieldLabel(id: string, fallback?: string): string {
    const key = `field.${id}`;
    return key in messages.en ? t(key) : (fallback ?? id);
}

/// Translated name of a filter operator (falls back to the given label)
export function opLabel(op: string, fallback?: string): string {
    const key = `op.${op}`;
    return key in messages.en ? t(key) : (fallback ?? op);
}

export function useI18n() {
    const $1t = get1t();
    const locale = computed<AppLocale>(() => ($1t.settings.value.language === 'pt-BR' ? 'pt-BR' : 'en'));
    return { t, locale };
}
