import { createApp } from 'vue';
import { Quasar, Dialog, Notify } from 'quasar';
import { get1t } from './scripts/onetagger';
import router from './scripts/router';
import iconSet from 'quasar/icon-set/mdi-v6';

// Style
import '@quasar/extras/mdi-v6/mdi-v6.css';
import 'quasar/src/css/index.sass';
import './style/app.scss';

import App from './App.vue';


// Handle WebView events
// @ts-ignore
window.onWebviewEvent = (e) => {
    get1t().onOSMessage(e);
}

// Disable native browser/WebView right-click menu (Back / Reload) app-wide.
// Bubble phase preserves all element-level custom context menus (<q-menu context-menu>, @contextmenu).
window.addEventListener('contextmenu', (e) => {
    e.preventDefault();
});


createApp(App)
    .use(router)
    .use(Quasar, {
        plugins: {
            Dialog, Notify
        },
        iconSet
    })
    .mount('#app');
