// The tones of the display components: each maps to a state or text token through a global
// `wl-tone-*` class (style/app.scss) that sets --tone.
export type Tone = 'default' | 'muted' | 'faint' | 'accent' | 'ok' | 'warn' | 'err' | 'info';

export const toneClass = (tone: Tone) => `wl-tone-${tone}`;
