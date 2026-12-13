import { describe, expect, test } from 'vitest';
import type { FileFacts } from '../../engine/index.ts';
import { FIRST_VIEW, VIEWS, viewIdOf } from './index.ts';

const facts = (diagnostics: FileFacts['diagnostics']) => ({ diagnostics }) as FileFacts;

describe('the views', () => {
  test('are Loops, Diagnostics, Text and SQL, the first one Loops, and only Loops beside the side panel', () => {
    expect([FIRST_VIEW, VIEWS.map(({ id, label, side }) => [id, label, side])]).toEqual([
      'loops',
      [
        ['loops', 'Loops', true],
        ['diagnostics', 'Diagnostics', false],
        ['text', 'Text', false],
        ['sql', 'SQL', false],
      ],
    ]);
  });

  test('count the diagnostics the engine read, and nothing when it refused them', () => {
    expect(VIEWS.map(({ count }) => count(facts({ kind: 'read', value: 0 })))).toEqual([
      { kind: 'none' },
      { kind: 'count', count: 0, unit: 'diagnostics' },
      { kind: 'none' },
      { kind: 'none' },
    ]);
    expect(VIEWS.map(({ count }) => count(facts({ kind: 'unavailable', reason: 'refused' })).kind)).toEqual(['none', 'none', 'none', 'none']);
  });

  test('take a name only when a view has it', () => {
    expect([viewIdOf('sql', 'loops'), viewIdOf('outline', 'text')]).toEqual(['sql', 'text']);
  });
});
