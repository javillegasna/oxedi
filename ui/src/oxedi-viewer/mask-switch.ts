// The mask's switch, written once for every part that shows one: checked masks patient data.
import type { MaskKind } from '../engine/index.ts';

/** The mask an `oxedi-switch-change` of the mask's switch chose. */
export const switchedMask = (event: CustomEvent<{ readonly checked: boolean }>): MaskKind => (event.detail.checked ? 'masked' : 'shown');
