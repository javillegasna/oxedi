import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import './ox-segment-ruler.ts';
import type { OxSegmentRuler, RulerMark, RulerPiece } from './ox-segment-ruler.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { rendered } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-segment-ruler', component: 'ox-segment-ruler' };

export default meta;

const value = (key: string, text: string, label: string) => ({ kind: 'value', key, text, label }) as const;
// SVC*HC:99213*100**1~ : a composite, a simple value, an empty element and a last one.
const PIECES: readonly RulerPiece[] = [
  { kind: 'id', text: 'SVC' },
  { kind: 'delimiter', text: '*' },
  { kind: 'element', key: '1', label: '01', parts: [value('1.1', 'HC', '01-1'), { kind: 'delimiter', text: ':' }, value('1.2', '99213', '01-2')] },
  { kind: 'delimiter', text: '*' },
  { kind: 'element', key: '2', label: '02', parts: [value('2.1', '100', '02')] },
  { kind: 'delimiter', text: '*' },
  { kind: 'element', key: '3', label: '03', parts: [value('3.1', '', '03')] },
  { kind: 'delimiter', text: '*' },
  { kind: 'element', key: '4', label: '04', parts: [value('4.1', '1', '04')] },
  { kind: 'delimiter', text: '~' },
];
const ruler = (marked: RulerMark = { kind: 'none' }) =>
  html`<ox-segment-ruler label="Segment 21" gutter="21" .pieces=${PIECES} .marked=${marked}></ox-segment-ruler>`;
const cells = (host: OxSegmentRuler) => [...(host.shadowRoot?.querySelectorAll('[role="listitem"]') ?? [])];

// Every element in its place with its position under it, a marked component tinted, in both themes.
export const Line: StoryObj = {
  parameters: { themes: 'both' },
  render: () => ruler({ kind: 'piece', key: '1.2' }),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-segment-ruler');
    await expect(cells(host).map((cell) => cell.getAttribute('aria-label'))).toEqual(['01: HC:99213', '02: 100', '03: empty', '04: 1']);
    await expect(host.shadowRoot?.querySelector('.value.hl')?.textContent).toBe('99213');
  },
};

// Hovering or focusing an element announces it, leaving announces none, and the arrows move between elements.
export const PointAndKeys: StoryObj = {
  render: () => ruler(),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-segment-ruler');
    const pointed: RulerMark[] = [];
    host.addEventListener('oxedi-piece-point', (event) => pointed.push(event.detail.mark));
    await userEvent.hover(cells(host)[1] ?? host);
    await userEvent.unhover(cells(host)[1] ?? host);
    (cells(host)[0] as HTMLElement | undefined)?.focus();
    await userEvent.keyboard('{ArrowRight}{End}');
    await waitFor(() => expect(host.shadowRoot?.activeElement?.getAttribute('aria-label')).toBe('04: 1'));
    await expect(pointed.slice(0, 2)).toEqual([{ kind: 'piece', key: '2' }, { kind: 'none' }]);
    await expect(pointed.at(-1)).toEqual({ kind: 'piece', key: '4' });
  },
};
