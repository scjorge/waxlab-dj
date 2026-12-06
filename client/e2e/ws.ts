// A thin man-in-the-middle over the app's websockets, for dialogs that only open on a backend event
// nothing in the UI can ask for (a platform repo manifest) or that need a service the tests don't
// have (a connected streaming account). Everything else passes through to the real backend.
import type { Page, WebSocketRoute } from '@playwright/test';

type Msg = Record<string, unknown>;

export interface FakeServer {
    /** Send `msg` to the app as if the backend had sent it (on the main connection) */
    push(msg: Msg): void;
}

export interface FakeServerOptions {
    /** Change or drop (return null) a backend message before the app sees it */
    fromServer?: (msg: Msg) => Msg | null;
    /** Answer a message of the app instead of the backend: return the reply, or undefined to pass it on */
    fromClient?: (msg: Msg) => Msg | null | undefined;
}

function parse(data: string | Buffer): Msg | null {
    try {
        return JSON.parse(typeof data === 'string' ? data : data.toString('utf8'));
    } catch {
        return null;
    }
}

/** Route the app's websockets through `opts`. Call it before the page loads the app */
export async function fakeServer(page: Page, opts: FakeServerOptions = {}): Promise<FakeServer> {
    const sockets: WebSocketRoute[] = [];
    await page.routeWebSocket(/\/ws$/, (ws) => {
        sockets.push(ws);
        const server = ws.connectToServer();
        ws.onMessage((data) => {
            const msg = parse(data);
            const reply = msg && opts.fromClient ? opts.fromClient(msg) : undefined;
            if (reply === undefined) server.send(data);
            else if (reply !== null) ws.send(JSON.stringify(reply));
        });
        server.onMessage((data) => {
            const msg = parse(data);
            if (!msg || !opts.fromServer) return ws.send(data);
            const out = opts.fromServer(msg);
            if (out) ws.send(JSON.stringify(out));
        });
    });
    return {
        push(msg) {
            sockets[0]?.send(JSON.stringify(msg));
        },
    };
}
