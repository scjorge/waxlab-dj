// Typed websocket protocol (CLAUDE.md, "Typed contract"). The message types are generated from the Rust
// types into `../generated/protocol.ts`; a field renamed in Rust breaks the type check here.
import type { ClientAction, ServerEvent } from '../generated/protocol';

export type { ClientAction, ServerEvent };

/** Name of a message the client can send */
export type ActionName = ClientAction['action'];
/** The message named `K` */
export type ActionOf<K extends ActionName> = Extract<ClientAction, { action: K }>;
/** The fields of the message named `K` (without `action`) */
export type ActionParams<K extends ActionName> = Omit<ActionOf<K>, 'action'>;

// A message without required fields can be sent without params
// eslint-disable-next-line @typescript-eslint/no-empty-object-type
type ParamsArg<K extends ActionName> = {} extends ActionParams<K>
    ? [params?: ActionParams<K>]
    : [params: ActionParams<K>];

/** Send a message: `send('explorerList', { path, pane })` (the fields are checked) */
export type Send = <K extends ActionName>(action: K, ...params: ParamsArg<K>) => void;

/** Name of a message the server can send */
export type EventName = ServerEvent['action'];
/** The server message named `K` */
export type EventOf<K extends EventName> = Extract<ServerEvent, { action: K }>;

/** Build the JSON text of a message */
export function encodeAction<K extends ActionName>(action: K, ...params: ParamsArg<K>): string {
    return JSON.stringify({ ...(params[0] ?? {}), action });
}

type Handler = (event: ServerEvent) => void;

/** Typed listeners of server messages: `events.on('explorerList', e => …)` gets `e` narrowed.
 *  Any number of listeners per message (6.1, R-036): the old `$1t.onXEvent = …` hooks had one
 *  slot, so a second screen listening silently took the events from the first. */
export class EventBus {
    private byAction = new Map<string, Set<Handler>>();
    private byPrefix = new Map<string, Set<Handler>>();

    on<K extends EventName>(action: K, handler: (event: EventOf<K>) => void): () => void {
        return this.add(this.byAction, action, handler as Handler);
    }

    /** Every message whose name starts with `prefix` (`onPrefix('renamer', …)`) */
    onPrefix<P extends string>(prefix: P, handler: (event: EventsWithPrefix<P>) => void): () => void {
        return this.add(this.byPrefix, prefix, handler as Handler);
    }

    /** Deliver `event`; returns how many listeners got it */
    emit(event: ServerEvent): number {
        let n = 0;
        // Copies: a listener may unsubscribe (or subscribe) while being called
        const call = (h: Handler) => {
            n++;
            // One broken listener must not take the message from the others
            try {
                h(event);
            } catch (e) {
                console.error(`listener of ${event.action} failed`, e);
            }
        };
        [...(this.byAction.get(event.action) ?? [])].forEach(call);
        for (const [prefix, set] of this.byPrefix) {
            if (event.action.startsWith(prefix)) [...set].forEach(call);
        }
        return n;
    }

    private add(map: Map<string, Set<Handler>>, key: string, handler: Handler): () => void {
        let set = map.get(key);
        if (!set) map.set(key, (set = new Set()));
        // The same function twice still counts once per subscription
        const h: Handler = (e) => handler(e);
        set.add(h);
        return () => {
            set.delete(h);
        };
    }
}

/** Server messages whose name starts with `P` (`EventsWithPrefix<'renamer'>`: the renamer's) */
export type EventsWithPrefix<P extends string> = Extract<ServerEvent, { action: `${P}${string}` }>;

/** Narrow a server message by the prefix of its name */
export function hasPrefix<P extends string>(event: ServerEvent, prefix: P): event is EventsWithPrefix<P> {
    return event.action.startsWith(prefix);
}

/** A folder dropped on the window / chosen in the OS (not a websocket message) */
export type OsBrowse = { action: 'browse'; path: string };
