import { describe, expect, test } from 'vitest';
import type { FileFacts } from '../../engine/index.ts';
import { FIRST_VIEW, VIEWS, viewIdOf } from './index.ts';
import { LOOPS_VIEW } from './loops/loops-view.ts';

const facts = (diagnostics: FileFacts['diagnostics']) => ({ diagnostics }) as FileFacts;

describe('the views', () => {
  test('are Loops, Diagnostics, Text and SQL, the first one Loops', () => {
    expect([FIRST_VIEW, VIEWS.map(({ id, label }) => [id, label])]).toEqual([
      'loops',
      [
        ['loops', 'Loops'],
        ['diagnostics', 'Diagnostics'],
        ['text', 'Text'],
        ['sql', 'SQL'],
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

test("the Loops tab holds the view when this build's flag is on, and its not-built row when it is off", () => {
  expect([VIEWS[0]?.id, VIEWS[0] === LOOPS_VIEW]).toEqual(['loops', __OXEDI_FLAG__.loopsView]);
});
