import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent, waitFor } from 'storybook/test';
import './ox-choice-group.ts';
import type { Choice, OxChoiceGroup } from './ox-choice-group.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part, rendered } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-choice-group', component: 'ox-choice-group' };

export default meta;

const CHOICES: readonly Choice[] = [
  { value: 'all', label: 'All 31' },
  { value: 'one', label: 'Level 1 integrity 11' },
  { value: 'two', label: 'Level 2 requirements 14' },
  { value: 'three', label: 'Level 3 balancing 6' },
];
const group = (value: string) => html`<ox-choice-group label="Show" value=${value} .choices=${CHOICES}></ox-choice-group>`;
const radios = (host: OxChoiceGroup) => [...(host.shadowRoot?.querySelectorAll('[role="radio"]') ?? [])];
const checked = (host: OxChoiceGroup) => radios(host).map((radio) => radio.getAttribute('aria-checked'));

// The chosen value raised among the others, one tab stop, in both themes.
export const Choices: StoryObj = {
  parameters: { themes: 'both' },
  render: () => group('two'),
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const host = await rendered(canvasElement, 'ox-choice-group');
    await expect(part(host, 'group', HTMLElement).getAttribute('role')).toBe('radiogroup');
    await expect(checked(host)).toEqual(['false', 'false', 'true', 'false']);
    await expect(radios(host).map((radio) => radio.getAttribute('tabindex'))).toEqual(['-1', '-1', '0', '-1']);
  },
};

// Clicking chooses; the arrows move and choose, wrapping at the ends; Home and End go to the ends.
export const ChooseByPointerAndKeys: StoryObj = {
  render: () => group('all'),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-choice-group');
    const chosen: string[] = [];
    host.addEventListener('oxedi-choice', (event) => chosen.push(event.detail.value));
    await userEvent.click(radios(host)[1] ?? host);
    await userEvent.keyboard('{ArrowRight}{End}{ArrowRight}{ArrowLeft}{Home}');
    await waitFor(() => expect(checked(host)).toEqual(['true', 'false', 'false', 'false']));
    await expect(chosen).toEqual(['one', 'two', 'three', 'all', 'three', 'all']);
    await expect(host.shadowRoot?.activeElement?.getAttribute('aria-checked')).toBe('true');
  },
};

// A value that names no choice selects the first.
export const UnknownValue: StoryObj = {
  render: () => group('none'),
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-choice-group');
    await expect([host.value, checked(host)[0]]).toEqual(['all', 'true']);
  },
};
