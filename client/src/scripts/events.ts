// Server messages for the whole app (6.1): the websocket hands every message to `events`, and
// each feature listens to its own. A component listens while it is mounted.
import { getCurrentInstance, onBeforeUnmount } from 'vue';
import { EventBus, type EventName, type EventOf, type EventsWithPrefix } from './protocol';

export const events = new EventBus();

/** Listen to one message while the calling component is mounted (or until the returned stop) */
export function useServerEvent<K extends EventName>(action: K, handler: (event: EventOf<K>) => void): () => void {
    return untilUnmount(events.on(action, handler));
}

/** Listen to every message with a name prefix while the calling component is mounted */
export function useServerEvents<P extends string>(prefix: P, handler: (event: EventsWithPrefix<P>) => void): () => void {
    return untilUnmount(events.onPrefix(prefix, handler));
}

function untilUnmount(off: () => void): () => void {
    if (getCurrentInstance()) onBeforeUnmount(off);
    return off;
}
