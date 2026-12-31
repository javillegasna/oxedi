// The files the viewer's stories and its views' stories read, as the in-memory tables answer them:
// what the engine reports for the fixtures balanced_5010_sample.txt and 837p/patient_claims.837, and
// made-up files at size.
import { NO_TABLES } from '../src/engine/index.ts';
import type { DetailsOf, DiagnosticRow, ElementDetail, Fact, FileFacts, FixedFile, LoopRow, Schema, SegmentId, SegmentsOf } from '../src/engine/index.ts';
import fixture from '../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?raw';
import claims from '../../crates/oxedi_core/tests/fixtures/837p/patient_claims.837?raw';

/** A file a build answers with its facts and segments. */
export type StoryFile = Extract<FixedFile, { readonly kind: 'file' }>;

export const read = (value: number): Fact<number> => ({ kind: 'read', value });

/** What the engine reports of a file, from its transaction set, its sizes and its diagnostics. */
const factsOf = (set: string, segments: number, bytes: number, pieces: number, diagnostics: Fact<number>): FileFacts => ({
  summary: { specVersion: '5010', transactionSet: set, guide: set === '837' ? 'X222A1' : 'X221A1', segments, bytes, elementDelimiter: '*', componentDelimiter: ':', segmentTerminator: '~', repetitionDelimiter: '^' },
  segments: read(pieces),
  diagnostics,
});

/** read_x12's refusal of `what`, naming the handle the in-memory registry makes. */
export const refused = (what: string): string => `Invalid Input Error: read_x12: "fixed-1.x12"${what}`;

/** Segments the engine does not read: every range fails with the refusal of `what`. */
export const failing =
  (what: string): SegmentsOf =>
  () => {
    throw new Error(refused(what));
  };

// The pieces of a fixture by index, as the engine cuts them: each line break opens the next.
const piecesOf = (text: string): ((index: number) => string) => {
  const pieces = text.match(/\n?[^~]*~|\n+$/g) ?? [];
  return (index) => pieces[index] ?? '';
};
const fromFixture = piecesOf(fixture);
const fromClaims = piecesOf(claims);
const synthetic = (index: number): string => `ROW*${index}~`;
const idOf = (piece: string): SegmentId => {
  const id = /^\n?([^*~\n]+)\*/.exec(piece)?.[1];
  return id === undefined ? { kind: 'unnamed' } : { kind: 'named', id };
};

// The rows of a range, built only for that range; a masked repository hides their text.
const segmentRows =
  (piece: (index: number) => string, total: number): SegmentsOf =>
  ({ first, limit }) =>
    Array.from({ length: Math.max(Math.min(limit, total - first), 0) }, (_, at) => {
      const segment = first + at;
      return { segment, id: idOf(piece(segment)), text: { kind: 'shown', text: piece(segment).replace(/^\n+/, '') } };
    });

const NOT_GIVEN = { kind: 'not-given' } as const;

// A piece decoded as the core splits it with the story files' `*`, `:` and `~`: no leading trivia and
// no terminator, then elements, then components; no repetition split, so ISA16 (`:`) is two empty components.
const decoded =
  (piece: (index: number) => string, total: number): DetailsOf =>
  (segment) => {
    if (segment < 0 || segment >= total) return { kind: 'unavailable', segment, reason: `the file has no segment ${segment}` };
    const line = piece(segment).replace(/^[ \t\r\n]+/, '').replace(/~$/, '');
    const [id = '', ...values] = line.split('*');
    let at = id.length;
    const elements = values.map((value, index): ElementDetail => {
      const start = at + 1;
      at = start + value.length;
      let offset = start;
      const components = value.split(':').map((text, part) => {
        const component = { position: part + 1, name: NOT_GIVEN, value: text, start: offset, end: offset + text.length };
        offset = component.end + 1;
        return component;
      });
      return { position: index + 1, name: NOT_GIVEN, components, start, end: at };
    });
    return { kind: 'shown', segment, id: idOf(piece(segment)), line, delimiters: { element: '*', component: ':', terminator: '~' }, elements };
  };

// The loops the engine reads in balanced_5010_sample.txt, each widened to the loops it holds.
const loop = (name: string, ordinal: number, depth: number, parent: number | 'root', first: number, last: number): LoopRow => ({
  name,
  ordinal,
  depth,
  parent: parent === 'root' ? { kind: 'root' } : { kind: 'loop', index: parent },
  first,
  last,
});
const FIXTURE_LOOPS: readonly LoopRow[] = [
  loop('interchange', 1, 0, 'root', 0, 61),
  loop('group', 1, 1, 0, 1, 60),
  loop('transaction', 1, 2, 1, 2, 59),
  loop('1000A', 1, 3, 2, 7, 11),
  loop('1000B', 1, 3, 2, 12, 15),
  loop('2000', 1, 3, 2, 16, 45),
  loop('2100', 1, 4, 5, 17, 35),
  loop('2110', 1, 5, 6, 24, 29),
  loop('2110', 2, 5, 6, 30, 35),
  loop('2100', 2, 4, 5, 36, 45),
  loop('2110', 3, 5, 9, 41, 45),
  loop('2000', 2, 3, 2, 46, 57),
  loop('2100', 3, 4, 11, 47, 53),
  loop('2110', 4, 5, 12, 52, 53),
  loop('2100', 4, 4, 11, 54, 57),
];

// The loops the engine reads in 837p/patient_claims.837.
const CLAIMS_LOOPS: readonly LoopRow[] = [
  loop('interchange', 1, 0, 'root', 0, 45),
  loop('group', 1, 1, 0, 1, 44),
  loop('transaction', 1, 2, 1, 2, 43),
  loop('1000A', 1, 3, 2, 4, 5),
  loop('1000B', 1, 3, 2, 6, 6),
  loop('2000A', 1, 3, 2, 7, 42),
  loop('2010AA', 1, 4, 5, 8, 11),
  loop('2000B', 1, 4, 5, 12, 42),
  loop('2010BA', 1, 5, 7, 14, 16),
  loop('2010BB', 1, 5, 7, 17, 17),
  loop('2000C', 1, 5, 7, 18, 28),
  loop('2010CA', 1, 6, 10, 20, 23),
  loop('2300', 1, 6, 10, 24, 28),
  loop('2400', 1, 7, 12, 26, 28),
  loop('2000C', 2, 5, 7, 29, 42),
  loop('2010CA', 2, 6, 14, 31, 34),
  loop('2300', 2, 6, 14, 35, 42),
  loop('2400', 2, 7, 16, 37, 39),
  loop('2400', 3, 7, 16, 40, 42),
];

// The envelope of a made-up file of `total` segments, then `inner` loops between ST and SE, each
// `width` segments: two of its own, then the rest in loops of the next depth, down to `depth`.
function madeUpLoops(total: number, width: number, depth: number): readonly LoopRow[] {
  const loops: LoopRow[] = [loop('interchange', 1, 0, 'root', 0, total - 1), loop('group', 1, 1, 0, 1, total - 2), loop('transaction', 1, 2, 1, 2, total - 3)];
  const ordinals = new Map<number, number>();
  const nest = (first: number, last: number, level: number, parent: number): void => {
    const ordinal = (ordinals.get(level) ?? 0) + 1;
    ordinals.set(level, ordinal);
    loops.push(loop(`L${level - 2}`, ordinal, level, parent, first, last));
    if (level < depth && last - first >= 2) nest(first + 2, last, level + 1, loops.length - 1);
  };
  for (let first = 3; first + width - 1 <= total - 4; first += width) nest(first, first + width - 1, 3, 2);
  return loops;
}

// No diagnostic, as the engine reports for the fixtures these files stand for.
const CLEAN = (): Fact<readonly DiagnosticRow[]> => ({ kind: 'read', value: [] });

export const AN_835: StoryFile = {
  kind: 'file',
  facts: factsOf('835', 62, 1597, 63, read(0)),
  segments: segmentRows(fromFixture, 63),
  details: decoded(fromFixture, 63),
  loops: () => ({ kind: 'read', value: FIXTURE_LOOPS }),
  diagnostics: CLEAN,
  free: NO_TABLES,
};

const columnsOf = (...names: string[]) => names.map((name) => ({ name, type: /0\d$/.test(name) ? 'VARCHAR' : 'BIGINT' }));

// Some of the tables the engine lists for the 837P, with some of their columns.
const CLAIMS_TABLES: Schema = {
  tables: [
    { name: '2300', rows: { kind: 'count', rows: 2 }, references: [], columns: columnsOf('row', 'segment', 'claim_information_clm01', 'claim_information_clm02') },
    { name: '2400', rows: { kind: 'count', rows: 3 }, references: [{ column: '2300', table: '2300' }], columns: columnsOf('row', 'segment', '2300', 'professional_service_sv101_02', 'professional_service_sv102') },
    { name: 'segments', rows: { kind: 'none' }, references: [], columns: columnsOf('segment') },
  ],
  unavailable: [],
};

export const AN_837P: StoryFile = {
  kind: 'file',
  facts: factsOf('837', 46, 1174, 47, read(0)),
  segments: segmentRows(fromClaims, 47),
  details: decoded(fromClaims, 47),
  loops: () => ({ kind: 'read', value: CLAIMS_LOOPS }),
  diagnostics: CLEAN,
  free: { ...NO_TABLES, schema: CLAIMS_TABLES },
};

// A made-up file of 30,000 segments, for the Text view at size.
export const THIRTY_THOUSAND: StoryFile = {
  kind: 'file',
  facts: factsOf('835', 30_000, 300_000, 30_000, read(0)),
  segments: segmentRows(synthetic, 30_000),
  details: decoded(synthetic, 30_000),
  loops: () => ({ kind: 'read', value: madeUpLoops(30_000, 10, 4) }),
  diagnostics: CLEAN,
  free: NO_TABLES,
};

// A made-up file nesting ten levels, deeper than the level marks tell apart.
export const DEEP: StoryFile = {
  kind: 'file',
  facts: factsOf('835', 46, 460, 46, read(0)),
  segments: segmentRows(synthetic, 46),
  details: decoded(synthetic, 46),
  loops: () => ({ kind: 'read', value: madeUpLoops(46, 20, 10) }),
  diagnostics: CLEAN,
  free: NO_TABLES,
};

// The three diagnostics of the docs' edited example, as the engine words them, at their places.
const path = (...steps: readonly [string, number][]) => steps.map(([name, ordinal]) => ({ name, ordinal }));
const ENVELOPE: readonly [string, number][] = [['interchange', 1], ['group', 1], ['transaction', 1]];
export const SOME_DIAGNOSTICS: readonly DiagnosticRow[] = [
  {
    level: 2,
    kind: 'TypeMismatch',
    rule: 'element DTM02 (date) is not a valid DT (date CCYYMMDD or YYMMDD)',
    place: { kind: 'element', segment: 53, element: 2 },
    path: path(...ENVELOPE, ['2000', 2], ['2100', 3], ['2110', 4]),
    datum: '2024017',
    origin: 'oxedi',
    code: { kind: 'none' },
  },
  {
    level: 3,
    kind: 'BalanceMismatch',
    rule: 'balancing rule "service_balance" fails in loop "2110" opened at segment #41: the amounts are off by -5.00',
    place: { kind: 'element', segment: 41, element: 2 },
    path: path(...ENVELOPE, ['2000', 1], ['2100', 2], ['2110', 3]),
    datum: '700',
    origin: 'oxedi',
    code: { kind: 'none' },
  },
  {
    level: 1,
    kind: 'ByteOrderMark',
    rule: 'the file starts with a UTF-8 byte order mark',
    place: { kind: 'segment', segment: 0 },
    path: path(['interchange', 1]),
    datum: '',
    origin: 'oxedi',
    code: { kind: 'none' },
  },
];

/** The 835 with the diagnostics above. */
export const DIAGNOSED: StoryFile = {
  ...AN_835,
  facts: { ...AN_835.facts, diagnostics: read(SOME_DIAGNOSTICS.length) },
  diagnostics: () => ({ kind: 'read', value: SOME_DIAGNOSTICS }),
};
