// The websocket to the backend (6.1). One connection per window.
import { encodeAction, type Send, type ServerEvent } from '../scripts/protocol';
import { EventBus } from '../scripts/protocol';
import { events } from '../scripts/events';
import { wsUrl } from '../scripts/utils';

let ws: WebSocket | undefined;
let resolveOpen: (() => void) | undefined;
let opened: Promise<void> | undefined = new Promise((res) => (resolveOpen = res));

/** Listeners of the stores. They get each message before the screens (`events`), so a screen
 *  reacting to a message already sees the state it changed. */
export const storeEvents = new EventBus();

/** Send a message (waits for the connection the first time) */
export const send: Send = (action, ...params) => {
    void sendText(encodeAction(action, ...params));
};

async function sendText(text: string) {
    if (opened) {
        await opened;
        opened = undefined;
    }
    ws!.send(text);
}

/** Deliver a server message: stores first, then the screens */
export function dispatch(json: ServerEvent) {
    const n = storeEvents.emit(json) + events.emit(json);
    if (n === 0) console.log(`Unhandled server message: ${json.action}`);
}

export function connect(hooks: { onOpen: () => void; onError: (msg: any) => void }) {
    ws = new WebSocket(wsUrl());
    ws.addEventListener('error', (e) => hooks.onError(e instanceof Event ? 'Websocket error!' : (e ?? 'Websocket error!')));
    ws.addEventListener('close', () => hooks.onError('WebSocket closed!'));
    ws.addEventListener('open', () => {
        resolveOpen?.();
        resolveOpen = undefined;
        hooks.onOpen();
    });
    ws.addEventListener('message', (event) => {
        const json = JSON.parse(event.data);
        if (!json.action) return;
        dispatch(json);
    });
}
