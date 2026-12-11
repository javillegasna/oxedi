import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html, nothing } from 'lit';
import { expect, spyOn, userEvent } from 'storybook/test';
import { OxButton } from './ox-button.ts';
import type { OxButtonSize, OxButtonVariant } from './ox-button.ts';
import { expectThemes } from '../../../.storybook/themes.ts';

const meta: Meta = {
  title: 'ox-button',
  component: 'ox-button',
};

export default meta;

const svg = (path: string) =>
  html`<svg slot="icon" aria-hidden="true" width="13" height="13" viewBox="0 0 16 16">
    <path d=${path} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" />
  </svg>`;
const icon = svg('M8 11V2M4.5 5.5L8 2l3.5 3.5M2.5 10v3.5h11V10');

async function rendered(canvasElement: HTMLElement, at = 0): Promise<[OxButton, HTMLButtonElement]> {
  const host = canvasElement.querySelectorAll('ox-button')[at];
  if (!(host instanceof OxButton)) {
    throw new Error(`the story rendered no <ox-button> number ${at + 1} in its canvas`);
  }
  await host.updateComplete;
  const inner = host.shadowRoot?.querySelector('button');
  if (!(inner instanceof HTMLButtonElement)) {
    throw new Error('the <ox-button> rendered no native <button> in its shadow root');
  }
  return [host, inner];
}

function must<T>(value: T | null, what: string): T {
  if (value === null) {
    throw new Error(`the story rendered no ${what}`);
  }
  return value;
}

function countClicks(host: OxButton): () => number {
  let clicks = 0;
  host.addEventListener('click', () => {
    clicks += 1;
  });
  return () => clicks;
}

const REST = { text: true, icon: false, pressed: false, disabled: false } as const;
type State = { readonly [flag in keyof typeof REST]: boolean };
const STATES: readonly State[] = [
  REST,
  { ...REST, icon: true },
  { ...REST, text: false, icon: true },
  { ...REST, pressed: true },
  { ...REST, disabled: true },
];

const ROWS: readonly [OxButtonVariant, readonly OxButtonSize[], string][] = [
  ['primary', ['md', 'sm', 'xs'], 'Open file'],
  ['secondary', ['md', 'sm', 'xs'], 'Show in Loops'],
  ['quiet', ['md', 'sm', 'xs'], 'Copy path'],
  ['inline', ['md'], 'Read them in Text'],
];

const cell = (variant: OxButtonVariant, size: OxButtonSize, text: string, state: State) =>
  html`<ox-button
    variant=${variant}
    size=${size}
    label=${state.text ? '' : text}
    ?toggle=${state.pressed}
    ?pressed=${state.pressed}
    ?disabled=${state.disabled}
    >${state.icon ? icon : nothing}${state.text ? text : nothing}</ox-button
  >`;

// The row sets a sans font because the inline variant takes the font of the text around it.
const galleryRow = ([variant, sizes, text]: (typeof ROWS)[number]) =>
  sizes.map(
    (size) =>
      html`<div
        style="display: flex; flex-wrap: wrap; align-items: center; gap: var(--ox-space-2);
          font-family: var(--ox-font-sans); font-size: var(--ox-text-sm)"
      >
        <code style="width: 13ch; color: var(--ox-text-muted)">${variant} ${size}</code>
        ${STATES.map((state) => cell(variant, size, text, state))}
      </div>`,
  );

export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div style="display: grid; gap: var(--ox-space-3)">${ROWS.map(galleryRow)}</div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const rows = ROWS.reduce((sum, [, sizes]) => sum + sizes.length, 0);
    await expect(canvasElement.querySelectorAll('ox-button')).toHaveLength(2 * rows * STATES.length);
  },
};

export const ClickAndKeys: StoryObj = {
  render: () => html`<ox-button variant="primary">${icon}Open file</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    const clicks = countClicks(host);
    await userEvent.click(host);
    await expect(clicks()).toBe(1);
    host.focus();
    await expect(host.shadowRoot?.activeElement).toBe(inner);
    await userEvent.keyboard('{Enter}');
    await userEvent.keyboard(' ');
    await expect(clicks()).toBe(3);
  },
};

export const Disabled: StoryObj = {
  render: () => html`<ox-button disabled>Show in Loops</ox-button>`,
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

// The colour a token resolves to where `near` sits, read from a probe beside it.
function resolved(token: string, near: Element): string {
  const probe = document.createElement('span');
  probe.style.color = `var(${token})`;
  near.after(probe);
  const colour = getComputedStyle(probe).color;
  probe.remove();
  return colour;
}

export const FocusRing: StoryObj = {
  render: () => html`<ox-button>Show in Loops</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    await expect(getComputedStyle(inner).outlineStyle).toBe('none');
    host.focus();
    await expect(inner.matches(':focus-visible')).toBe(true);
    const ring = getComputedStyle(inner);
    await expect([ring.outlineStyle, ring.outlineWidth, ring.outlineOffset]).toEqual(['solid', '2px', '1px']);
    await expect(ring.outlineColor).toBe(resolved('--ox-focus-ring', host));
  },
};

export const Toggle: StoryObj = {
  render: () => html`<ox-button variant="quiet" size="xs">Errors</ox-button>`,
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
    await expect([host.pressed, inner.getAttribute('aria-pressed')]).toEqual([false, 'false']);
  },
};

// Without a label an icon-only button has no name: the component says so on the console, and
// the accessibility check would fail; the label names it and becomes its tooltip.
export const IconOnly: StoryObj = {
  render: () => html``,
  play: async ({ canvasElement }) => {
    const errors = spyOn(console, 'error').mockImplementation(() => undefined);
    try {
      const host = Object.assign(document.createElement('ox-button'), { variant: 'quiet', size: 'xs' });
      host.innerHTML = '<svg slot="icon" aria-hidden="true" width="13" height="13"></svg>';
      canvasElement.append(host);
      const [, inner] = await rendered(canvasElement);
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('has no name: set its label'));
      await expect(inner.hasAttribute('aria-label')).toBe(false);
      host.label = 'Zoom in';
      await host.updateComplete;
      await expect([inner.getAttribute('aria-label'), inner.title]).toEqual(['Zoom in', 'Zoom in']);
      const box = inner.getBoundingClientRect();
      await expect([box.width, box.height]).toEqual([24, 24]);
      await expect(errors).toHaveBeenCalledTimes(1);
    } finally {
      errors.mockRestore();
    }
  },
};

export const Form: StoryObj = {
  render: () => html`<form>
    <input name="query" value="CLP" aria-label="Query" />
    <ox-button type="submit" variant="primary">Run</ox-button>
    <ox-button type="reset">Clear</ox-button>
    <ox-button>Help</ox-button>
  </form>`,
  play: async ({ canvasElement }) => {
    const buttons = await Promise.all([0, 1, 2].map((at) => rendered(canvasElement, at)));
    const [[submit, inner], [reset], [plain]] = buttons;
    const input = must(canvasElement.querySelector('input'), '<input>');
    let submits = 0;
    must(canvasElement.querySelector('form'), '<form>').addEventListener('submit', (event) => {
      event.preventDefault();
      submits += 1;
    });
    await userEvent.click(submit);
    await userEvent.click(plain);
    await expect(submits).toBe(1);
    inner.focus();
    await userEvent.keyboard('{Enter}');
    await expect(submits).toBe(2);
    await userEvent.type(input, '05');
    await expect(input.value).toBe('CLP05');
    await userEvent.click(reset);
    await expect(input.value).toBe('CLP');
  },
};

// Properties reflect to attributes, and an attribute outside its union falls back to the default.
export const Attributes: StoryObj = {
  render: () => html`<ox-button variant="loud" size="huge" type="send">Run</ox-button>`,
  play: async ({ canvasElement }) => {
    const [host] = await rendered(canvasElement);
    const names = ['variant', 'size', 'type', 'disabled', 'toggle', 'pressed'];
    const read = () => names.map((name) => host.getAttribute(name));
    await expect([host.variant, host.size, host.type]).toEqual(['secondary', 'md', 'button']);
    await expect(read()).toEqual(['secondary', 'md', 'button', null, null, null]);
    Object.assign(host, { variant: 'quiet', size: 'xs', type: 'reset' });
    Object.assign(host, { disabled: true, toggle: true, pressed: true });
    await host.updateComplete;
    await expect(read()).toEqual(['quiet', 'xs', 'reset', '', '', '']);
  },
};

// One pressed button at a time: the page owns the choice and sets `pressed` on each click.
function pressOne(event: Event): void {
  const chosen = event.target instanceof Element ? event.target.closest('ox-button') : null;
  for (const button of chosen?.parentElement?.querySelectorAll('ox-button') ?? []) {
    button.pressed = button === chosen;
  }
}

export const Segmented: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<div
    role="group"
    aria-label="Theme"
    @click=${pressOne}
    style="display: inline-flex; gap: 2px; padding: 2px; border: 1px solid var(--ox-line-strong);
      border-radius: var(--ox-radius-lg); background: var(--ox-surface-1)"
  >
    <ox-button variant="quiet" size="xs" toggle pressed>${svg('M8 2v2M8 12v2M2 8h2M12 8h2')}Light</ox-button>
    <ox-button variant="quiet" size="xs" toggle>${svg('M13 10A6 6 0 0 1 6 3a6 6 0 1 0 7 7z')}Dark</ox-button>
  </div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const [light, lightInner] = await rendered(canvasElement, 0);
    const [dark, darkInner] = await rendered(canvasElement, 1);
    await userEvent.click(dark);
    await Promise.all([light.updateComplete, dark.updateComplete]);
    const pressed = [lightInner, darkInner].map((inner) => inner.getAttribute('aria-pressed'));
    await expect(pressed).toEqual(['false', 'true']);
    await expect(getComputedStyle(darkInner).fontWeight).toBe('600');
  },
};

export const LongLabelInNarrowBox: StoryObj = {
  render: () => html`<div style="width: 140px">
    <ox-button>${icon}Show the loops that hold segment 13,388</ox-button>
  </div>`,
  play: async ({ canvasElement }) => {
    const [host, inner] = await rendered(canvasElement);
    const label = must(inner.querySelector('[part="label"]'), 'label part');
    await expect(host.getBoundingClientRect().width).toBeLessThanOrEqual(140);
    await expect(label.scrollWidth).toBeGreaterThan(label.clientWidth);
    await expect(host.textContent?.trim()).toBe('Show the loops that hold segment 13,388');
  },
};
