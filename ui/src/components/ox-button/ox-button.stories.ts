import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html } from 'lit';
import { expect, userEvent } from 'storybook/test';
import { OxButton } from './ox-button.ts';

const meta: Meta = {
  title: 'ox-button',
  component: 'ox-button',
};

export default meta;

/** The first `ox-button` of the canvas, rendered and updated, with its inner native button. */
async function rendered(canvasElement: HTMLElement): Promise<[OxButton, HTMLButtonElement]> {
  const host = canvasElement.querySelector('ox-button');
  if (!(host instanceof OxButton)) {
    throw new Error('the story rendered no <ox-button> element in its canvas');
  }
  await host.updateComplete;
  const inner = host.shadowRoot?.querySelector('button');
  if (!(inner instanceof HTMLButtonElement)) {
    throw new Error('the <ox-button> rendered no native <button> in its shadow root');
  }
  return [host, inner];
}

/** Counts the clicks that reach a listener on the host. */
function countClicks(host: OxButton): () => number {
  let clicks = 0;
  host.addEventListener('click', () => {
    clicks += 1;
  });
  return () => clicks;
}

/** Every variant, enabled and disabled, and a toggle off and on, in the light and dark themes. */
export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`
    <ox-button variant="primary">Run</ox-button>
    <ox-button>Show more</ox-button>
    <ox-button variant="inline">segment 7</ox-button>
    <ox-button variant="primary" disabled>Run</ox-button>
    <ox-button disabled>Show more</ox-button>
    <ox-button variant="inline" disabled>segment 7</ox-button>
    <ox-button toggle>Errors</ox-button>
    <ox-button toggle pressed>Warnings</ox-button>
    <ox-button variant="primary" toggle pressed>Info</ox-button>
    <ox-button variant="inline" toggle pressed>segment 9</ox-button>
  `,
  play: async ({ canvasElement }) => {
    const themes = [...canvasElement.querySelectorAll('[data-theme]')].map((panel) =>
      panel.getAttribute('data-theme'),
    );
    await expect(themes).toEqual(['light', 'dark']);
    await expect(canvasElement.querySelectorAll('ox-button')).toHaveLength(20);
  },
};

/** One click on the button reaches the host's listener once. */
export const Click: StoryObj = {
  render: () => html`<ox-button>Run</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host] = await rendered(canvasElement);
    const clicks = countClicks(host);
    await userEvent.click(host);
    await expect(clicks()).toBe(1);
  },
};

/** While disabled, no click reaches a listener: not a pointer click, nor a scripted one. */
export const Disabled: StoryObj = {
  render: () => html`<ox-button disabled>Run</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    const clicks = countClicks(host);
    await userEvent.click(host);
    inner.click();
    host.click();
    await expect(clicks()).toBe(0);
    await expect(inner.disabled).toBe(true);
  },
};

/** With the focus on the button, Enter and Space each activate it once. */
export const Keyboard: StoryObj = {
  render: () => html`<ox-button>Run</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    const clicks = countClicks(host);
    host.focus();
    await expect(host.shadowRoot?.activeElement).toBe(inner);
    await userEvent.keyboard('{Enter}');
    await expect(clicks()).toBe(1);
    await userEvent.keyboard(' ');
    await expect(clicks()).toBe(2);
  },
};

/** Focusing the host puts the focus on its inner button. */
export const FocusDelegation: StoryObj = {
  render: () => html`<ox-button>Run</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    host.focus();
    await expect(document.activeElement).toBe(host);
    await expect(host.shadowRoot?.activeElement).toBe(inner);
  },
};

/** The host owns `pressed`: the button never flips it, and `aria-pressed` exists only with `toggle`. */
export const Toggle: StoryObj = {
  render: () => html`<ox-button>Errors</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    host.pressed = true;
    await host.updateComplete;
    await expect(inner.hasAttribute('aria-pressed')).toBe(false);

    host.toggle = true;
    host.pressed = false;
    await host.updateComplete;
    await expect(inner.getAttribute('aria-pressed')).toBe('false');
    await userEvent.click(host);
    await host.updateComplete;
    await expect(host.pressed).toBe(false);

    host.addEventListener('click', () => {
      host.pressed = !host.pressed;
    });
    await userEvent.click(host);
    await host.updateComplete;
    await expect(host.pressed).toBe(true);
    await expect(inner.getAttribute('aria-pressed')).toBe('true');
  },
};

/** Every property is written back to its attribute, and every attribute sets its property. */
export const Reflection: StoryObj = {
  render: () => html`<ox-button>Run</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host] = await rendered(canvasElement);
    await expect(host.getAttribute('variant')).toBe('secondary');
    for (const name of ['disabled', 'toggle', 'pressed'] as const) {
      await expect(host.hasAttribute(name)).toBe(false);
    }

    host.variant = 'primary';
    host.disabled = true;
    host.toggle = true;
    host.pressed = true;
    await host.updateComplete;
    await expect(host.getAttribute('variant')).toBe('primary');
    for (const name of ['disabled', 'toggle', 'pressed'] as const) {
      await expect(host.hasAttribute(name)).toBe(true);
    }

    host.setAttribute('variant', 'inline');
    host.removeAttribute('disabled');
    await host.updateComplete;
    await expect(host.variant).toBe('inline');
    await expect(host.disabled).toBe(false);
  },
};
