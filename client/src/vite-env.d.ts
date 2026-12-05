/// <reference types="vite/client" />

declare module '*.vue' {
    import type { DefineComponent } from 'vue'
    const component: DefineComponent<object, object, any>
    export default component
}

/** The desktop webview's bridge (wry). Absent when the interface runs in a browser (`--server`):
 *  callers wrap `ipc.postMessage` in try/catch and fall back to the websocket. */
interface Window {
    ipc: { postMessage(message: string): void };
    onWebviewEvent: (event: any) => void;
}
