import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent } from 'storybook/test';
import './ox-switch.ts';
import type { OxSwitch } from './ox-switch.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part, rendered, withErrors } from '../../../.storybook/stories.ts';

const meta: Meta = { title: 'ox-switch', component: 'ox-switch' };

export default meta;

const control = (host: OxSwitch): HTMLButtonElement => part(host, 'switch', HTMLButtonElement);

// Each flip the switch announces, as the `checked` values its events carried.
function flips(host: OxSwitch): boolean[] {
  const seen: boolean[] = [];
  host.addEventListener('oxedi-switch-change', (event) => seen.push(event.detail.checked));
  return seen;
}

// Off and on, in both themes, each a switch with its state for assistive technology.
export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div style="display: grid; gap: var(--ox-space-2)">
    <ox-switch>Mask patient data</ox-switch>
    <ox-switch checked>Mask patient data</ox-switch>
  </div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const [off, on] = [await rendered(canvasElement, 'ox-switch', 0), await rendered(canvasElement, 'ox-switch', 1)];
    await expect([control(off).getAttribute('role'), control(off).getAttribute('aria-checked')]).toEqual(['switch', 'false']);
    await expect(control(on).getAttribute('aria-checked')).toBe('true');
  },
};

// A click, Space and Enter each flip it, reflect `checked` and announce the new state once.
export const Flips: StoryObj = {
  render: () => html`<ox-switch>Mask patient data</ox-switch>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-switch');
    const seen = flips(host);
    await userEvent.click(control(host));
    await expect([host.checked, host.hasAttribute('checked'), control(host).getAttribute('aria-checked')]).toEqual([true, true, 'true']);
    host.focus();
    await userEvent.keyboard(' ');
    await userEvent.keyboard('{Enter}');
    await host.updateComplete;
    await expect(seen).toEqual([true, false, true]);
  },
};

// Setting `checked` from the page changes the state and announces nothing: only the user flips it.
export const SetByThePage: StoryObj = {
  render: () => html`<ox-switch>Mask patient data</ox-switch>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-switch');
    const seen = flips(host);
    host.checked = true;
    await host.updateComplete;
    await expect([control(host).getAttribute('aria-checked'), seen]).toEqual(['true', []]);
  },
};

// A switch without a label names nothing to a screen reader: the component says so once.
export const MissingLabel: StoryObj = {
  render: () => html``,
  play: ({ canvasElement }) =>
    withErrors(async (errors) => {
      canvasElement.append(document.createElement('ox-switch'));
      const host = await rendered(canvasElement, 'ox-switch');
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('<ox-switch> has no label'));
      host.textContent = 'Mask patient data';
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledTimes(1);
    }),
};
