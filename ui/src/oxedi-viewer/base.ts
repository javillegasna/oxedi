// `engine-base` read from the element's attribute, apart from view.ts so that the view's tests run in
// Node without loading DuckDB-WASM.
import { EngineBaseError, engineUrls } from '../engine/host.ts';
import type { Base } from './view.ts';

/** The attribute's value, or `null` when the element has none, read against the page's URL. */
export function baseOf(value: string | null, page: string): Base {
  if (value === null) return { kind: 'absent' };
  try {
    return { kind: 'urls', urls: engineUrls(value, page) };
  } catch (error) {
    if (error instanceof EngineBaseError) return { kind: 'refused', message: error.message };
    throw error;
  }
}
