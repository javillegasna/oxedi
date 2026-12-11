import { css } from 'lit';

/** The meaning a small display component carries: no state, a success, a note, a caution, a failure. */
export type Tone = 'neutral' | 'ok' | 'info' | 'warn' | 'error';

// The tone is the host's `tone` attribute, so one sheet gives the same three colours to every
// component that adopts it: --ox-tone-fg (text), --ox-tone-bg (fill) and --ox-tone-edge (border).
// A component paints with those and never names a tone; an unknown value keeps the neutral set.
export const toneStyles = css`
  :host {
    --ox-tone-fg: var(--ox-text-muted);
    --ox-tone-bg: var(--ox-surface-2);
    --ox-tone-edge: var(--ox-line-strong);
  }
  :host([tone='ok']) {
    --ox-tone-fg: var(--ox-ok);
    --ox-tone-bg: var(--ox-ok-bg);
    --ox-tone-edge: var(--ox-ok);
  }
  :host([tone='info']) {
    --ox-tone-fg: var(--ox-info);
    --ox-tone-bg: var(--ox-info-bg);
    --ox-tone-edge: var(--ox-info);
  }
  :host([tone='warn']) {
    --ox-tone-fg: var(--ox-warn);
    --ox-tone-bg: var(--ox-warn-bg);
    --ox-tone-edge: var(--ox-warn);
  }
  :host([tone='error']) {
    --ox-tone-fg: var(--ox-error);
    --ox-tone-bg: var(--ox-error-bg);
    --ox-tone-edge: var(--ox-error);
  }
`;
