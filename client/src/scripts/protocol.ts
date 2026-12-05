// Typed websocket protocol (phase 4, ADR 006). The message types are generated from the Rust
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

type Handlers = { [K in EventName]?: Array<(event: EventOf<K>) => void> };

/** Typed listeners of server messages: `events.on('explorerList', e => …)` gets `e` narrowed */
export class EventBus {
    private handlers: Handlers = {};

    on<K extends EventName>(action: K, handler: (event: EventOf<K>) => void): () => void {
        const list = (this.handlers[action] ??= []) as Array<(event: EventOf<K>) => void>;
        list.push(handler);
        return () => {
            const i = list.indexOf(handler);
            if (i >= 0) list.splice(i, 1);
        };
    }

    emit(event: ServerEvent) {
        const list = this.handlers[event.action as EventName] as Array<(event: ServerEvent) => void> | undefined;
        list?.forEach(h => h(event));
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
