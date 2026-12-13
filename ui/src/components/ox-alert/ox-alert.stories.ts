import type { Meta, StoryObj } from '@storybook/web-components-vite';
import { html, nothing } from 'lit';
import { expect } from 'storybook/test';
import './ox-alert.ts';
import type { AlertTone, AlertVariant, OxAlert } from './ox-alert.ts';
import '../ox-button/ox-button.ts';
import { expectThemes } from '../../../.storybook/themes.ts';
import { part as shadowPart, rendered, withErrors } from '../../../.storybook/stories.ts';

const meta: Meta = {
  title: 'ox-alert',
  component: 'ox-alert',
};

export default meta;

async function alerts(canvasElement: HTMLElement): Promise<[OxAlert, ...OxAlert[]]> {
  const [first, ...rest] = canvasElement.querySelectorAll('ox-alert');
  if (!first) {
    throw new Error('the story rendered no <ox-alert> element in its canvas');
  }
  await Promise.all([first, ...rest].map((alert) => alert.updateComplete));
  return [first, ...rest];
}

const part = (host: Element, name: string) => shadowPart(host, name, Element);

const style = (element: Element, property: 'color' | 'backgroundColor' | 'borderTopColor', pseudo?: string) =>
  getComputedStyle(element, pseudo)[property];

type Problem = {
  readonly tone: AlertTone;
  readonly title: string;
  readonly message: string;
  readonly hint: string;
  readonly rule: string;
  readonly element: string;
  readonly path: string;
  readonly raw: readonly [string, string, string];
};

const CLAIM: Problem = {
  tone: 'error',
  title: 'Claim CLM-0002 does not balance',
  message: 'Charge 650.00 minus payment 500.00 is 150.00, but its adjustments total 100.00.',
  hint: 'Look for a missing CAS in the claim or in its service lines.',
  rule: 'claim-balance',
  element: 'CLP03',
  path: 'interchange#1 / group#1 / transaction#1 / 2000#1 / 2100#2 / CLP',
  raw: ['CLP*CLM-0002*1*', '650', '*500*0*12*CN-0000000002*11*1~'],
};

const DATE: Problem = {
  tone: 'warn',
  title: 'Service date after the production date',
  message: 'Service date 2026-12-18 is after the production date 2026-12-01 (DTM*405).',
  hint: 'A service cannot be paid before it happens; check the date.',
  rule: 'date-after-production',
  element: 'DTM02',
  path: 'interchange#1 / group#1 / transaction#1 / 2000#1 / 2100#3 / 2110#1 / DTM',
  raw: ['DTM*472*', '20261218', '~'],
};

const PROBLEMS: readonly Problem[] = [CLAIM, DATE];

// The underline reads the severity's colour that the alert passes down to its slotted content.
const underline = 'text-decoration: underline wavy var(--ox-alert-severity) 1.5px; text-underline-offset: 6px';

// A card in the diagnostics list has every part; in a segment's detail it is tinted and keeps
// only the title, the message and the place.
const alert = (problem: Problem, variant: AlertVariant) => {
  const card = variant === 'card';
  const [before, faulty, after] = problem.raw;
  return html`<ox-alert tone=${problem.tone} variant=${variant}>
    <span slot="title">${problem.title}</span>
    ${card ? html`<ox-button slot="action" size="sm">Show in Loops</ox-button>` : nothing}
    ${problem.message} <span style="color: var(--ox-text-muted)">${problem.hint}</span>
    <div slot="where">
      <code>${problem.rule}</code> element <b>${problem.element}</b>${card ? html` · ${problem.path}` : nothing}
    </div>
    ${card ? html`<div slot="raw">${before}<span style=${underline}>${faulty}</span>${after}</div>` : nothing}
  </ox-alert>`;
};

const VARIANTS: readonly AlertVariant[] = ['card', 'tinted'];

export const Gallery: StoryObj = {
  parameters: { themes: 'both' },
  render: () =>
    html`<div style="display: grid; gap: var(--ox-space-3)">
      ${VARIANTS.flatMap((variant) => PROBLEMS.map((problem) => alert(problem, variant)))}
    </div>`,
  play: async ({ canvasElement }) => {
    await expectThemes(canvasElement, ['light', 'dark']);
    const [error, warn, tinted] = await alerts(canvasElement);
    await expect(canvasElement.querySelectorAll('ox-alert')).toHaveLength(2 * VARIANTS.length * PROBLEMS.length);
    if (!error || !warn || !tinted) {
      throw new Error('the gallery rendered fewer than three alerts in its first panel');
    }
    // The edge, the shape and the pill's word share the tone's colour, and the tints differ by variant.
    const severity = (host: OxAlert) => [
      style(part(host, 'alert'), 'backgroundColor', '::before'),
      getComputedStyle(part(host, 'mark')).stroke,
      style(part(part(host, 'severity'), 'pill'), 'color'),
    ];
    await expect(new Set(severity(error)).size).toBe(1);
    await expect(severity(warn)).not.toEqual(severity(error));
    const fill = (host: OxAlert) => [style(part(host, 'alert'), 'backgroundColor'), style(part(host, 'alert'), 'borderTopColor')];
    await expect(fill(tinted)).not.toEqual(fill(error));
  },
};

export const SeverityWithoutColour: StoryObj = {
  render: () => html`${PROBLEMS.map((problem) => alert(problem, 'card'))}`,
  play: async ({ canvasElement }) => {
    const found = await alerts(canvasElement);
    const words = found.map((host) => part(host, 'severity').textContent);
    await expect(words).toEqual(['Error: ', 'Warning: ']);
    const pills = found.map((host) => part(host, 'severity'));
    await expect(pills.map((pill) => [pill.localName, pill.getAttribute('tone')])).toEqual([
      ['ox-status-pill', 'error'],
      ['ox-status-pill', 'warn'],
    ]);
    const shapes = found.map((host) => part(host, 'mark').querySelector('path')?.getAttribute('d'));
    await expect(new Set(shapes).size).toBe(2);
    await expect(found.map((host) => part(host, 'mark').getAttribute('aria-hidden'))).toEqual(['true', 'true']);
  },
};

// The action sits on the title's line at the right; the place and the raw segment line up under
// the message, and a raw segment too long for the card ends in an ellipsis.
export const LayoutInNarrowBox: StoryObj = {
  render: () => html`<div style="width: 320px">${alert(CLAIM, 'card')}</div>`,
  play: async ({ canvasElement }) => {
    const [host] = await alerts(canvasElement);
    const box = (selector: string) => {
      const found = host.querySelector(selector) ?? host.shadowRoot?.querySelector(selector);
      if (!found) {
        throw new Error(`the story rendered no ${selector}`);
      }
      return found.getBoundingClientRect();
    };
    const [heading, action, message] = ['[part="heading"]', '[slot="action"]', '[part="message"]'].map(box);
    const [where, raw] = ['[slot="where"]', '[slot="raw"]'].map(box);
    await expect(host.getBoundingClientRect().width).toBeLessThanOrEqual(320);
    await expect(action?.left).toBeGreaterThan(heading?.right ?? Infinity);
    await expect(action?.top).toBeLessThan(message?.top ?? 0);
    await expect([where?.left, raw?.left]).toEqual([message?.left, message?.left]);
    const rawElement = host.querySelector('[slot="raw"]');
    await expect(rawElement?.scrollWidth).toBeGreaterThan(rawElement?.clientWidth ?? Infinity);
    const card = part(host, 'alert');
    await expect(card.scrollWidth).toBeLessThanOrEqual(card.clientWidth);
  },
};

// Properties reflect to attributes, and an attribute outside its union falls back to the default.
export const Attributes: StoryObj = {
  render: () => html`
    <ox-alert tone="ok" variant="loud"><span slot="title">Not an alert tone</span>Text</ox-alert>
    <ox-alert><span slot="title">The defaults</span>Text</ox-alert>
  `,
  play: async ({ canvasElement }) => {
    const found = await alerts(canvasElement);
    const read = () => found.map((host) => [host.tone, host.getAttribute('tone'), host.getAttribute('variant')]);
    await expect(read()).toEqual([
      ['error', 'error', 'card'],
      ['error', 'error', 'card'],
    ]);
    const [first] = found;
    Object.assign(first, { tone: 'warn', variant: 'tinted' });
    await first.updateComplete;
    await expect(read()[0]).toEqual(['warn', 'warn', 'tinted']);
  },
};

export const Role: StoryObj = {
  render: () => html`
    <ox-alert><span slot="title">Failed</span>The file could not be read.</ox-alert>
    <ox-alert role="status" tone="warn"><span slot="title">Reading</span>3 unmatched segments.</ox-alert>
  `,
  play: async ({ canvasElement }) => {
    const found = await alerts(canvasElement);
    await expect(found.map((host) => host.getAttribute('role'))).toEqual(['alert', 'status']);
  },
};

// Without a title the alert says so on the console, once, and stops when one is slotted.
export const MissingTitle: StoryObj = {
  render: () => html``,
  play: ({ canvasElement }) =>
    withErrors(async (errors) => {
      const host = document.createElement('ox-alert');
      host.textContent = 'The file could not be read.';
      canvasElement.append(host);
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledWith(expect.stringContaining('has no title'));
      const title = Object.assign(document.createElement('span'), { slot: 'title', textContent: 'Unreadable file' });
      host.append(title);
      await new Promise((settled) => requestAnimationFrame(settled));
      await host.updateComplete;
      host.tone = 'warn';
      await host.updateComplete;
      await expect(errors).toHaveBeenCalledTimes(1);
    }),
};

// Neutral states no severity: its ring has no exclamation, and the pill says the author's word.
export const NeutralWithItsWord: StoryObj = {
  parameters: { themes: 'both' },
  render: () => html`<ox-alert role="article" tone="neutral"><span slot="word">SNIP 2</span><span slot="title">TypeMismatch</span>element DTM02 (date) is not a valid DT</ox-alert>`,
  play: async ({ canvasElement }) => {
    const host = await rendered(canvasElement, 'ox-alert');
    await expect([host.tone, host.getAttribute('role')]).toEqual(['neutral', 'article']);
    await expect(host.shadowRoot?.querySelector('[part="severity"]')?.getAttribute('tone')).toBe('neutral');
    await expect(host.querySelector('[slot="word"]')?.textContent).toBe('SNIP 2');
  },
};
