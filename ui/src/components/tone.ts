import { unsafeCSS } from 'lit';
import styles from './tone.css?inline';

export type Tone = 'neutral' | 'ok' | 'info' | 'warn' | 'error' | 'adjusted';

export const toneStyles = unsafeCSS(styles);
