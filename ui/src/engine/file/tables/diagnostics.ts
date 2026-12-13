// The `diagnostics` table: what the engine found wrong in the file. The views read its count only.
import type { Fact } from '../../ports/repository.ts';
import type { Table } from './table.ts';

export const DIAGNOSTICS: Table<Fact<number>> = {
  name: 'oxedi_diagnostics',
  from: 'diagnostics',
  refused: 'unavailable',
  open: async ({ count }) => count,
};
