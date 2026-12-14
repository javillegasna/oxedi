// The views of the loaded file, in tab order, as data: adding a view is its folder and one row here,
// and a view behind a build-time flag is cut here and nowhere else.
import { NO_COUNT, notBuilt } from '../frame-data.ts';
import type { ViewRow } from '../frame-data.ts';
import { DIAGNOSTICS_VIEW } from './diagnostics/diagnostics-view.ts';
import { LOOPS_VIEW } from './loops/loops-view.ts';
import { TEXT_VIEW } from './text/text-view.ts';

export const VIEWS: readonly ViewRow[] = [
  LOOPS_VIEW,
  DIAGNOSTICS_VIEW,
  TEXT_VIEW,
  notBuilt({ id: 'sql', label: 'SQL', count: () => NO_COUNT }, 'Queries over the file cannot be written here yet.'),
];

export const FIRST_VIEW = 'loops';

/** The id of the view named `name`, or `current` when no view has that name. */
export const viewIdOf = (name: string, current: string): string => VIEWS.find((view) => view.id === name)?.id ?? current;
