import { readFileSync, readdirSync } from 'node:fs';
import { basename, dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, test } from 'vitest';

// The engine's modules (a folder, or index and host at its root), the viewer's parts and views, and
// the modules each may use; a test or story may also use its row's `tests`. Every other engine root
// file follows the host row. A part or a view may use the viewer's data files, the generic
// components and the engine's index; a view never uses the host, a part or another view; the views
// table (`views`) lists the views, and only the frame uses parts and that table.
const TABLE: Readonly<Record<string, { readonly uses: readonly string[]; readonly tests: readonly string[] }>> = {
  ports: { uses: [], tests: [] },
  machine: { uses: [], tests: [] },
  duckdb: { uses: ['ports', 'machine'], tests: [] },
  memory: { uses: ['ports'], tests: [] },
  file: { uses: ['ports', 'machine'], tests: ['memory'] },
  index: { uses: ['ports', 'memory', 'file'], tests: [] },
  host: { uses: ['ports', 'duckdb', 'file'], tests: ['index'] },
  'part/title-bar': { uses: ['components', 'index', 'viewer-data'], tests: [] },
  'part/side-panel': { uses: ['viewer-data'], tests: [] },
  'part/status-bar': { uses: ['viewer-data'], tests: [] },
  'part/intake': { uses: ['components', 'index', 'viewer-data'], tests: [] },
  'part/question': { uses: ['components'], tests: [] },
  'part/drop-veil': { uses: [], tests: [] },
  // A view's stories read the story helpers and files of .storybook/ (`other`).
  'view/text': { uses: ['components', 'index', 'viewer-data', 'segment-pages'], tests: ['other'] },
  'view/diagnostics': { uses: ['components', 'index', 'viewer-data', 'segment-pages'], tests: ['other'] },
  'view/loops': { uses: ['components', 'index', 'viewer-data', 'segment-pages'], tests: ['other'] },
  // Its examples' test runs them in the real engine, built as the host builds it.
  'view/sql': { uses: ['components', 'index', 'viewer-data'], tests: ['other', 'host'] },
  // The file's overview across the frame: a file-wide element over the engine's door, not a view.
  overview: { uses: ['components', 'index', 'viewer-data', 'segment-pages'], tests: ['other'] },
  // The segments read so far, a page at a time: what views share, over the engine's door alone.
  'segment-pages': { uses: ['index'], tests: [] },
  views: { uses: ['viewer-data', 'view/text', 'view/loops', 'view/diagnostics', 'view/sql'], tests: ['index'] },
  // The build-time flags' type and their file: a cut point reads only the constants the build defines.
  flags: { uses: [], tests: [] },
  'part/frame': {
    uses: ['components', 'index', 'viewer-data', 'part/title-bar', 'part/side-panel', 'part/status-bar', 'views', 'overview'],
    tests: [],
  },
};
// The viewer's data files, which its parts may read; its other root files are the host's (`viewer-host`).
const VIEWER_DATA = ['view.ts', 'selection.ts', 'navigation.ts', 'frame-data.ts', 'sample.ts', 'mask-switch.ts'];
// Outside the engine only the host element's folder may import host.ts; every other file imports index.ts.
const HOST_ELEMENT = 'oxedi-viewer';
// Only the DuckDB adapter imports the engine library and its Arrow results.
const ENGINE_PACKAGES = ['@duckdb/duckdb-wasm', 'apache-arrow'];

const SRC = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ENGINE = join(SRC, 'engine');
const PARTS = join(SRC, HOST_ELEMENT, 'components');
const VIEWS = join(SRC, HOST_ELEMENT, 'views');
const SEGMENT_PAGES = join(SRC, HOST_ELEMENT, 'segment-pages');
const OVERVIEW = join(SRC, HOST_ELEMENT, 'overview');
const FLAG_FILES = [join(SRC, 'flags.ts'), join(SRC, 'flags.json')];
const TEST_FILE = /\.(test|stories)\.ts$/;

interface Import {
  readonly file: string;
  readonly line: number;
  readonly spec: string;
}
/** Where a file sits: in the engine or among the viewer's parts and views, which the table checks, or elsewhere. */
type Place = { readonly kind: 'engine' | 'part' | 'other'; readonly module: string };

const shown = (path: string): string => `ui/${relative(join(SRC, '..'), path).split(sep).join('/')}`;
const at = ({ file, line, spec }: Import): string => `${shown(file)}:${line} · ${spec}`;

function sourceFiles(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sourceFiles(path);
    return entry.name.endsWith('.ts') ? [path] : [];
  });
}

// Static imports and re-exports (one statement may span lines), side-effect imports, and import().
const SPECIFIER = /^\s*(?:import|export)\b[^'";]*?\bfrom\s*['"]([^'"]+)['"]|^\s*import\s*['"]([^'"]+)['"]|\bimport\(\s*['"]([^'"]+)['"]\s*\)/gm;

function importsOf(file: string): Import[] {
  const text = readFileSync(file, 'utf8');
  return [...text.matchAll(SPECIFIER)].map((match) => {
    const spec = match[1] ?? match[2] ?? match[3] ?? '';
    const line = text.slice(0, match.index + match[0].lastIndexOf(spec)).split('\n').length;
    return { file, line, spec };
  });
}

function engineModule(path: string): Place {
  const [first = '', ...rest] = relative(ENGINE, path).split(sep);
  if (rest.length > 0) return { kind: 'engine', module: first };
  return { kind: 'engine', module: first === 'index.ts' ? 'index' : 'host' };
}

const within = (path: string, folder: string): boolean => path.startsWith(folder + sep);

function placeOf(path: string): Place {
  if (within(path, ENGINE)) return engineModule(path);
  if (within(path, PARTS)) return { kind: 'part', module: `part/${relative(PARTS, path).split(sep)[0] ?? ''}` };
  if (FLAG_FILES.includes(path)) return { kind: 'part', module: 'flags' };
  if (within(path, SEGMENT_PAGES)) return { kind: 'part', module: 'segment-pages' };
  if (within(path, OVERVIEW)) return { kind: 'part', module: 'overview' };
  if (dirname(path) === VIEWS) return { kind: 'part', module: 'views' };
  if (within(path, VIEWS)) return { kind: 'part', module: `view/${relative(VIEWS, path).split(sep)[0] ?? ''}` };
  if (within(path, join(SRC, 'components'))) return { kind: 'other', module: 'components' };
  if (dirname(path) !== join(SRC, HOST_ELEMENT)) return { kind: 'other', module: 'other' };
  return { kind: 'other', module: VIEWER_DATA.includes(basename(path)) ? 'viewer-data' : 'viewer-host' };
}

function packageProblem(imp: Import): string[] {
  const name = ENGINE_PACKAGES.find((pkg) => imp.spec === pkg || imp.spec.startsWith(`${pkg}/`));
  if (name === undefined || imp.file.startsWith(join(ENGINE, 'duckdb') + sep)) return [];
  return [`${name} is imported outside engine/duckdb/ · ${at(imp)} · reach the engine through its ports, or move this code into engine/duckdb/`];
}

function doorProblem(imp: Import, target: string): string[] {
  const doors = imp.file.startsWith(join(SRC, HOST_ELEMENT) + sep) ? ['index.ts', 'host.ts'] : ['index.ts'];
  if (doors.some((door) => target === join(ENGINE, door))) return [];
  const door = doors.join(' or engine/');
  return [`${shown(imp.file)} reaches the engine past its door · ${at(imp)} · import it from engine/${door}, or add it to that door`];
}

function tableProblem(imp: Import, from: string, to: string): string[] {
  const row = TABLE[from] ?? { uses: [], tests: [] };
  const allowed = TEST_FILE.test(imp.file) ? [...row.uses, ...row.tests] : row.uses;
  if (allowed.includes(to)) return [];
  const fix = `import what ${from} needs from a module its row lists, or add "${to}" to the row of ${from} when the design allows it`;
  return [`${from} uses ${to}, which the table does not allow · ${at(imp)} · ${fix}`];
}

/** The problems of one import; an import the table checks is added to `edges`. */
function problemsOf(imp: Import, edges: Set<string>): string[] {
  if (!imp.spec.startsWith('.')) return packageProblem(imp);
  const target = resolve(dirname(imp.file), imp.spec.replace(/\?.*$/, ''));
  const [from, to] = [placeOf(imp.file), placeOf(target)];
  if (from.kind === 'other') return to.kind === 'engine' ? doorProblem(imp, target) : [];
  if ((from.kind === 'engine' && to.kind !== 'engine') || from.module === to.module) return [];
  edges.add(`${from.module} ${to.module}${TEST_FILE.test(imp.file) ? ' test' : ''}`);
  return tableProblem(imp, from.module, to.module);
}

function unusedEntries(edges: ReadonlySet<string>): string[] {
  const used = (from: string, to: string, tests: boolean): boolean =>
    edges.has(`${from} ${to} test`) || (!tests && edges.has(`${from} ${to}`));
  return Object.entries(TABLE).flatMap(([from, row]) => [
    ...row.uses.filter((to) => !used(from, to, false)).map((to) => `uses "${to}" in the row of ${from}`),
    ...row.tests.filter((to) => !used(from, to, true)).map((to) => `tests "${to}" in the row of ${from}`),
  ]).map((entry) => `${entry} is used by no file · ui/src/engine/architecture.test.ts · TABLE · remove it from the row`);
}

// Depth-first from each module; a module met again on the current path closes a cycle.
function cycleFrom(module: string, next: ReadonlyMap<string, readonly string[]>, path: readonly string[]): string[] {
  if (path.includes(module)) return [...path.slice(path.indexOf(module)), module];
  for (const to of next.get(module) ?? []) {
    const cycle = cycleFrom(to, next, [...path, module]);
    if (cycle.length > 0) return cycle;
  }
  return [];
}

function cycles(edges: ReadonlySet<string>): string[] {
  const next = new Map<string, string[]>();
  for (const [from = '', to = ''] of [...edges].map((edge) => edge.split(' '))) next.set(from, [...(next.get(from) ?? []), to]);
  const cycle = [...next.keys()].map((module) => cycleFrom(module, next, [])).find((found) => found.length > 0) ?? [];
  if (cycle.length === 0) return [];
  return [`the table's modules form a cycle: ${cycle.join(' → ')} · ui/src · imports between them · move what both need into a module both may use`];
}

test('the engine and the viewer\'s parts keep their modules, doors and engine library where the table puts them', () => {
  const edges = new Set<string>();
  const problems = sourceFiles(SRC).flatMap(importsOf).flatMap((imp) => problemsOf(imp, edges));
  expect([...problems, ...unusedEntries(edges), ...cycles(edges)]).toEqual([]);
});
