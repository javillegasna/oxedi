import { unsafeCSS } from 'lit';
import styles from './tone.css?inline';

/** The meaning a small display component carries: no state, a success, a note, a caution, a failure. */
export type Tone = 'neutral' | 'ok' | 'info' | 'warn' | 'error';

export const toneStyles = unsafeCSS(styles);
