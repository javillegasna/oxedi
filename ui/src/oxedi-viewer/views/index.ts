// The views of the loaded file, in tab order, as data: adding a view is its folder and one row here,
// and a view behind a build-time flag is cut here and nowhere else.
import { NO_COUNT, counted, notBuilt } from '../frame-data.ts';
import type { ViewRow } from '../frame-data.ts';
import { LOOPS_VIEW } from './loops/loops-view.ts';
import { TEXT_VIEW } from './text/text-view.ts';

const LOOPS_NOT_BUILT = notBuilt({ id: 'loops', label: 'Loops', count: () => NO_COUNT }, 'The loops of the file are not shown here yet.', 'beside');

export const VIEWS: readonly ViewRow[] = [
  // A constant at build time: with the flag off the bundler drops the Loops view and all it alone uses.
  __OXEDI_FLAG__.loopsView ? LOOPS_VIEW : LOOPS_NOT_BUILT,
  notBuilt(
    { id: 'diagnostics', label: 'Diagnostics', count: (facts) => counted(facts.diagnostics, 'diagnostics') },
    'The diagnostics of the file are not listed here yet.',
  ),
  TEXT_VIEW,
  notBuilt({ id: 'sql', label: 'SQL', count: () => NO_COUNT }, 'Queries over the file cannot be written here yet.'),
];

export const FIRST_VIEW = 'loops';

/** The id of the view named `name`, or `current` when no view has that name. */
export const viewIdOf = (name: string, current: string): string => VIEWS.find((view) => view.id === name)?.id ?? current;
