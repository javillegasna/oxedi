import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, test } from 'vitest';

// The engine's modules (a folder, or index and host at its root) and the modules each may use; a
// test or story may also use its row's `tests`. Every other root file follows the host row.
const TABLE: Readonly<Record<string, { readonly uses: readonly string[]; readonly tests: readonly string[] }>> = {
  ports: { uses: [], tests: [] },
  machine: { uses: [], tests: [] },
  duckdb: { uses: ['ports', 'machine'], tests: [] },
  memory: { uses: ['ports'], tests: [] },
  file: { uses: ['ports', 'machine'], tests: ['memory'] },
  index: { uses: ['ports', 'memory', 'file'], tests: [] },
  host: { uses: ['duckdb', 'file'], tests: ['index'] },
};
// Outside the engine only these files may import host.ts; every other one imports index.ts.
const HOST_ELEMENT = ['oxedi-viewer.ts', 'oxedi-viewer.stories.ts'];
// Only the DuckDB adapter imports the engine library and its Arrow results.
const ENGINE_PACKAGES = ['@duckdb/duckdb-wasm', 'apache-arrow'];

const SRC = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const ENGINE = join(SRC, 'engine');
const TEST_FILE = /\.(test|stories)\.ts$/;

interface Import {
  readonly file: string;
  readonly line: number;
  readonly spec: string;
}
type Place = { readonly inEngine: false } | { readonly inEngine: true; readonly module: string };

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

function placeOf(path: string): Place {
  const parts = relative(ENGINE, path).split(sep);
  const [first = '', ...rest] = parts;
  if (first === '..') return { inEngine: false };
  if (rest.length > 0) return { inEngine: true, module: first };
  return { inEngine: true, module: first === 'index.ts' ? 'index' : 'host' };
}

function packageProblem(imp: Import): string[] {
  const name = ENGINE_PACKAGES.find((pkg) => imp.spec === pkg || imp.spec.startsWith(`${pkg}/`));
  if (name === undefined || imp.file.startsWith(join(ENGINE, 'duckdb') + sep)) return [];
  return [`${name} is imported outside engine/duckdb/ · ${at(imp)} · reach the engine through its ports, or move this code into engine/duckdb/`];
}

function doorProblem(imp: Import, target: string): string[] {
  const doors = HOST_ELEMENT.some((name) => imp.file === join(SRC, name)) ? ['index.ts', 'host.ts'] : ['index.ts'];
  if (doors.some((door) => target === join(ENGINE, door))) return [];
  const door = doors.join(' or engine/');
  return [`${shown(imp.file)} reaches the engine past its door · ${at(imp)} · import it from engine/${door}, or add it to that door`];
}

function tableProblem(imp: Import, from: string, to: string): string[] {
  const row = TABLE[from] ?? { uses: [], tests: [] };
  const allowed = TEST_FILE.test(imp.file) ? [...row.uses, ...row.tests] : row.uses;
  if (allowed.includes(to)) return [];
  const fix = `depend on a port in ports/, or add "${to}" to the row of ${from} when the design allows it`;
  return [`${from} uses ${to}, which the table does not allow · ${at(imp)} · ${fix}`];
}

/** The problems of one import; an import between two engine modules is added to `edges`. */
function problemsOf(imp: Import, edges: Set<string>): string[] {
  if (!imp.spec.startsWith('.')) return packageProblem(imp);
  const target = resolve(dirname(imp.file), imp.spec.replace(/\?.*$/, ''));
  const [from, to] = [placeOf(imp.file), placeOf(target)];
  if (!to.inEngine) return [];
  if (!from.inEngine) return doorProblem(imp, target);
  if (from.module === to.module) return [];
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
  return [`the engine's folders form a cycle: ${cycle.join(' → ')} · ui/src/engine · imports between them · move what both need into a folder both may use`];
}

test('the engine keeps its folders, doors and engine library where the table puts them', () => {
  const edges = new Set<string>();
  const problems = sourceFiles(SRC).flatMap(importsOf).flatMap((imp) => problemsOf(imp, edges));
  expect([...problems, ...unusedEntries(edges), ...cycles(edges)]).toEqual([]);
});
