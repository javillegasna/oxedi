import type { StoryObj } from '@storybook/web-components-vite';
import { LitElement } from 'lit';
import type { TemplateResult } from 'lit';
import { spyOn } from 'storybook/test';

/** The `at`-th `tag` element of the canvas, defined and rendered. */
export async function rendered<K extends keyof HTMLElementTagNameMap>(
  canvas: Element,
  tag: K,
  at = 0,
): Promise<HTMLElementTagNameMap[K]> {
  const host = canvas.querySelectorAll(tag)[at];
  if (!(host instanceof LitElement)) {
    throw new Error(`the story rendered no defined <${tag}> number ${at + 1} in its canvas`);
  }
  await host.updateComplete;
  return host;
}

/** A story that draws `render` and plays `play` on the first `tag` element it rendered. */
export function storyOf<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  render: () => TemplateResult,
  play: (host: HTMLElementTagNameMap[K]) => Promise<void>,
): StoryObj {
  return { render, play: async ({ canvasElement }) => play(await rendered(canvasElement, tag)) };
}

/** The element of `host`'s shadow root that carries the part `name`, checked to be a `type`. */
export function part<T extends Element>(host: Element, name: string, type: abstract new () => T): T {
  const found = host.shadowRoot?.querySelector(`[part~="${name}"]`);
  if (!(found instanceof type)) {
    throw new Error(`the <${host.localName}> rendered no ${name} part of type ${type.name}`);
  }
  return found;
}

const silenceErrors = () => spyOn(console, 'error').mockImplementation(() => undefined);

/** Runs `check` with `console.error` silenced and recorded, and restores it afterwards. */
export async function withErrors(check: (errors: ReturnType<typeof silenceErrors>) => Promise<void>): Promise<void> {
  const errors = silenceErrors();
  try {
    await check(errors);
  } finally {
    errors.mockRestore();
  }
}
