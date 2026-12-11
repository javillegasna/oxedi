import { expect } from 'storybook/test';

export type Theme = 'light' | 'dark';

// The colour a token resolves to in one theme, read from its light-dark(light, dark) as loaded.
function tokenColour(token: string, theme: Theme): string {
  const written = getComputedStyle(document.documentElement).getPropertyValue(token).trim();
  const pair = /^light-dark\(\s*([^,]+?)\s*,\s*(.+?)\s*\)$/.exec(written);
  if (!pair?.[1] || !pair[2]) {
    const found = JSON.stringify(written);
    throw new Error(`${token} is ${found}, not the light-dark(light, dark) tokens.css writes`);
  }
  const probe = document.createElement('div');
  probe.style.backgroundColor = theme === 'light' ? pair[1] : pair[2];
  document.body.append(probe);
  const colour = getComputedStyle(probe).backgroundColor;
  probe.remove();
  return colour;
}

/** Expects the canvas's panels to carry `themes`, each painted in its own whatever the page's scheme. */
export async function expectThemes(canvas: HTMLElement, themes: readonly Theme[]): Promise<void> {
  const panels = [...canvas.querySelectorAll<HTMLElement>('[data-theme]')];
  await expect(panels.map((panel) => panel.getAttribute('data-theme'))).toEqual(themes);
  const root = document.documentElement.style;
  try {
    for (const page of ['light', 'dark'] as const) {
      root.colorScheme = page;
      const painted = panels.map((panel) => getComputedStyle(panel).backgroundColor);
      await expect(painted).toEqual(themes.map((theme) => tokenColour('--ox-surface', theme)));
    }
  } finally {
    root.colorScheme = '';
  }
}

// The colour a token resolves to where `near` sits, read from a probe beside it.
export function resolved(token: string, near: Element): string {
  const probe = document.createElement('span');
  probe.style.color = `var(${token})`;
  near.after(probe);
  const colour = getComputedStyle(probe).color;
  probe.remove();
  return colour;
}
