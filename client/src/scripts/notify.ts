// The app's notifications (toasts): every one goes through `notify`, so where they show and how
// each tone looks is decided here once. Use it instead of `Notify.create` / `$q.notify` (ESLint
// refuses those elsewhere).
import { Notify, type QNotifyCreateOptions } from 'quasar';

/** How a notification looks: the tones the app uses, from Quasar's default to an error */
const TONES = {
    /** Quasar's default look */
    plain: {},
    dark: { color: 'dark', textColor: 'white' },
    /** Something started or finished, nothing to act on */
    neutral: { color: 'raised', textColor: 'white' },
    /** Undone or cancelled */
    muted: { color: 'raised', textColor: 'white' },
    /** Done at once (copied, sent, saved) */
    accent: { color: 'primary', textColor: 'black' },
    highlight: { color: 'amber-6', textColor: 'black' },
    success: { color: 'positive', textColor: 'black' },
    info: { color: 'info', textColor: 'black' },
    warning: { color: 'warning', textColor: 'black' },
    error: { color: 'negative', textColor: 'white' },
} as const;

export type NotifyTone = keyof typeof TONES;

/** Where notifications show: bottom right, above the player (ADR 004) */
export const NOTIFY_POSITION = 'bottom-right';
/** Quasar's own default, kept for the notifications that never set one */
const DEFAULT_TIMEOUT = 5000;

export interface NotifyAction {
    label?: string;
    icon?: string;
    /** The tone's text colour when not given */
    color?: string;
    handler?: () => void;
}

export interface NotifyOptions {
    tone?: NotifyTone;
    /** Milliseconds on screen; 0 stays until closed */
    timeout?: number;
    caption?: string;
    icon?: string;
    /** A bar showing the time left */
    progress?: boolean;
    actions?: NotifyAction[];
    /** `top`: a banner about the whole app (e.g. it must reload) */
    banner?: boolean;
}

/** What `notify` hands to Quasar (exported for the spec) */
export function notifyConfig(message: string, o: NotifyOptions = {}): QNotifyCreateOptions & { actions?: NotifyAction[] } {
    const tone = TONES[o.tone ?? 'plain'] as { color?: string; textColor?: string };
    return {
        message,
        ...tone,
        position: o.banner ? ('top' as const) : NOTIFY_POSITION,
        timeout: o.timeout ?? DEFAULT_TIMEOUT,
        ...(o.caption !== undefined ? { caption: o.caption } : {}),
        ...(o.icon ? { icon: o.icon } : {}),
        ...(o.progress ? { progress: true } : {}),
        ...(o.actions?.length ? { actions: o.actions.map(a => ({ color: tone.textColor, ...a })) } : {}),
    };
}

export function notify(message: string, options: NotifyOptions = {}) {
    // eslint-disable-next-line no-restricted-syntax -- the one place that creates them
    Notify.create(notifyConfig(message, options));
}
