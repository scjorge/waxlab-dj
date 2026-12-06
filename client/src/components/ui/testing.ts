// Test helpers for the components/ui specs: mount with Quasar installed, and read a component's
// style block (the CSS contract that keeps a dialog from scrolling sideways).
import { mount, type ComponentMountingOptions } from '@vue/test-utils';
import * as quasar from 'quasar';
import type { Component, Directive } from 'vue';

// The app gets Quasar's components from its Vite plugin; a spec registers them all
const isComponent = (v: unknown): v is Component => typeof v === 'object' && v !== null && 'name' in v && 'setup' in v;
const components = Object.fromEntries(Object.entries(quasar).filter(([k, v]) => /^Q[A-Z]/.test(k) && isComponent(v)));
const directives: Record<string, Directive> = { ClosePopup: quasar.ClosePopup };

export function mountUi<C extends Component>(component: C, options: ComponentMountingOptions<C> = {} as ComponentMountingOptions<C>) {
    return mount(component, {
        ...options,
        attachTo: document.body,
        global: { ...(options.global ?? {}), plugins: [[quasar.Quasar, { components, directives }]] },
    });
}

/** The `<style>` blocks of a single-file component's source, whitespace collapsed */
export function styleOf(source: string): string {
    return [...source.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((m) => m[1]).join('\n').replace(/\s+/g, ' ');
}
