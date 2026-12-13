// The views of the loaded file, in tab order, as data: adding a view is its folder and one row here.
import { NO_COUNT, counted, notBuilt } from '../frame-data.ts';
import type { ViewRow } from '../frame-data.ts';
import { TEXT_VIEW } from './text/text-view.ts';

export const VIEWS: readonly ViewRow[] = [
  notBuilt({ id: 'loops', label: 'Loops', count: () => NO_COUNT, side: true }, 'The loops of the file are not shown here yet.'),
  notBuilt(
    { id: 'diagnostics', label: 'Diagnostics', count: (facts) => counted(facts.diagnostics, 'diagnostics'), side: false },
    'The diagnostics of the file are not listed here yet.',
  ),
  TEXT_VIEW,
  notBuilt({ id: 'sql', label: 'SQL', count: () => NO_COUNT, side: false }, 'Queries over the file cannot be written here yet.'),
];

export const FIRST_VIEW = 'loops';

/** The id of the view named `name`, or `current` when no view has that name. */
export const viewIdOf = (name: string, current: string): string => VIEWS.find((view) => view.id === name)?.id ?? current;
