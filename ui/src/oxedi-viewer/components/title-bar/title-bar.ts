// The frame's title bar: the open file's tab with its size and Close, and the mask's switch.
import { html, svg, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import '../../../components/ox-button/ox-button.ts';
import '../../../components/ox-switch/ox-switch.ts';
import type { MaskKind } from '../../../engine/index.ts';
import styles from './title-bar.css?inline';

export const titleBarStyles = unsafeCSS(styles);

export interface TitleBar {
  readonly name: string;
  /** In bytes. */
  readonly size: number;
  readonly mask: MaskKind;
  readonly onMask: (mask: MaskKind) => void;
  readonly onClose: () => void;
}

const CLOSE = svg`<path d="M3 3l6 6M9 3l-6 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />`;

const kilobytes = (size: number): string => `${(size / 1024).toFixed(1)} KB`;

export function titleBar({ name, size, mask, onMask, onClose }: TitleBar): TemplateResult {
  const flipped = (event: CustomEvent<{ readonly checked: boolean }>): void => onMask(event.detail.checked ? 'masked' : 'shown');
  return html`<div part="title-bar">
    <div class="file" title=${name}>
      <span class="name">${name}</span><span class="size">${kilobytes(size)}</span>
      <ox-button variant="quiet" size="xs" label="Close ${name}" @click=${onClose}
        ><svg slot="icon" width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">${CLOSE}</svg></ox-button
      >
    </div>
    <span class="spacer"></span>
    <ox-switch ?checked=${mask === 'masked'} @oxedi-switch-change=${flipped}>Mask patient data</ox-switch>
  </div>`;
}
