import { expect, test } from 'vitest';
import { runningOf } from './free.ts';

test('a fixed answer lands a task later, one that never lands answers cancelled once cancelled, and a late cancel changes nothing', async () => {
  const landed = runningOf({ kind: 'refused', message: 'Parser Error' });
  const never = runningOf({ kind: 'never' });
  never.cancel();
  expect([await landed.answer, await never.answer]).toEqual([{ kind: 'refused', message: 'Parser Error' }, { kind: 'cancelled' }]);
  landed.cancel();
  expect(await landed.answer).toEqual({ kind: 'refused', message: 'Parser Error' });
});
