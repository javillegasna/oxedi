// What covers the element while a file is dragged over it, and takes the drop.
import { html, unsafeCSS } from 'lit';
import type { TemplateResult } from 'lit';
import styles from './drop-veil.css?inline';

export const dropVeilStyles = unsafeCSS(styles);

export interface DropVeil {
  readonly onLeave: () => void;
  readonly onFiles: (files: readonly File[]) => void;
}

/** Covers the element while a file is dragged over it; dropping the file opens it. */
export function dropVeil({ onLeave, onFiles }: DropVeil): TemplateResult {
  const dropped = (event: DragEvent): void => {
    event.preventDefault();
    onFiles([...(event.dataTransfer?.files ?? [])]);
  };
  return html`<div part="drop-veil" @dragover=${(event: DragEvent) => event.preventDefault()} @dragleave=${onLeave} @drop=${dropped}>
    <div>Release to read it here</div>
  </div>`;
}
