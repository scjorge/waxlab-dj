import { createRouter, createWebHashHistory } from 'vue-router';

import Index from '../views/Index.vue';
import Renamer from '../views/Renamer.vue';
import Loudness from '../views/Loudness.vue';
import Converter from '../views/Converter.vue';
import Analyzer from '../views/Analyzer.vue';
import Repair from '../views/Repair.vue';
import Stream from '../views/Stream.vue';

// Required for hot reload, idk why it broke
const AutotaggerStatus = () => import('../views/AutotaggerStatus.vue');
const Autotagger = () => import('../views/Autotagger.vue');
const LibraryTabs = () => import('../views/LibraryTabs.vue');
const Library = () => import('../views/Library.vue');
const LibraryExport = () => import('../views/LibraryExport.vue');
const QuickTag = () => import('../views/QuickTag.vue');
const Edit = () => import('../views/Edit.vue');
const Explorer = () => import('../views/Explorer.vue');
const Playlists = () => import('../views/Playlists.vue');
const Discovery = () => import('../views/Discovery.vue');
// Developer page (DevTools → UI gallery): the layout components in their states
const UiGallery = () => import('../views/UiGallery.vue');

const history = createWebHashHistory();

const routes = [
    {
        path: '/',
        component: Index
    },
    {
        path: '/tools',
        redirect: '/autotagger'
    },
    {
        path: '/autotagger',
        component: Autotagger
    },
    {
        path: '/autotagger/status',
        component: AutotaggerStatus
    },
    {
        path: '/library',
        component: LibraryTabs,
        children: [
            { path: '', component: Library },
            { path: 'export', component: LibraryExport },
        ],
    },
    {
        path: '/tag',
        component: QuickTag
    },
    {
        path: '/explorer',
        component: Explorer
    },
    {
        path: '/playlists',
        component: Playlists
    },
    {
        path: '/discovery',
        component: Discovery
    },
    {
        path: '/edit',
        component: Edit
    },
    {
        path: '/renamer',
        component: Renamer
    },
    {
        path: '/loudness',
        component: Loudness
    },
    {
        path: '/converter',
        component: Converter
    },
    {
        path: '/analyzer',
        component: Analyzer
    },
    {
        path: '/repair',
        component: Repair
    },
    {
        path: '/stream',
        component: Stream
    },
    {
        path: '/ui-gallery',
        component: UiGallery
    }
];

const router = createRouter({
    history,
    routes
});

export default router;
