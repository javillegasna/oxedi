import { unsafeCSS } from 'lit';
import styles from './tone.css?inline';

export const TONES = ['neutral', 'ok', 'info', 'warn', 'error', 'adjusted'] as const;
export type Tone = (typeof TONES)[number];

export const toneStyles = unsafeCSS(styles);
