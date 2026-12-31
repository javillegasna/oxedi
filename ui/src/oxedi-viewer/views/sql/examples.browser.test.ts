import { afterAll, beforeAll, expect, test } from 'vitest';
import { DuckDbEngine, FileSession, SqlFileTables, engineUrls } from '../../../engine/host.ts';
import type { FileState, LoadedFile, MaskKind, QueryAnswer } from '../../../engine/index.ts';
import { examplesOf } from './examples.ts';
import { sqlName } from './schema-list.ts';
import claims from '../../../../../crates/oxedi_core/tests/fixtures/837p/patient_claims.837?url';
import faults from '../../../../../crates/oxedi_core/tests/fixtures/837p/hierarchy_faults.837?url';
import findings from '../../../../../crates/oxedi_core/tests/fixtures/masked_findings_5010_sample.txt?url';
import eligibility from '../../../../../crates/oxedi_core/tests/fixtures/guides/eligibility_4010.271?url';
import contexts from '../../../../../crates/oxedi_core/tests/repetitions/context_5010.999?url';
import united from '../../../../../crates/oxedi_core/tests/samples/edi835_test_united.rmt?url';
import enrollment from '../../../../tests/files/enrollment_5010.834?url';

const failed = (error: unknown) => expect.unreachable(String(error));
const engine = new DuckDbEngine(engineUrls('/engine/', location.href), failed);
beforeAll(() => engine.start());
afterAll(() => engine.stop());

async function opened(url: string, mask: MaskKind): Promise<{ readonly session: FileSession; readonly file: LoadedFile }> {
  const session = new FileSession(engine, new SqlFileTables(engine, engine), failed, mask);
  const states: FileState[] = [];
  session.subscribe((state) => states.push(state));
  await session.open('a file', await (await fetch(url)).blob());
  const last = states.at(-1);
  return { session, file: last?.kind === 'loaded' ? last.file : expect.unreachable(JSON.stringify(last)) };
}

// A file of each set: two with claims and diagnostics, and three of guides read into automatic tables only,
// each with the examples its tables give when read shown.
const FIXTURES = [
  ['835', findings, ['Claims and their payment', 'Adjustments by reason', 'Rows of adjustments', 'services joined to claims', 'adjustments joined to services', 'Segments with diagnostics']],
  ['837', faults, ['Claims and their charge', 'Service lines and their claim', 'Rows of 2300', '2400 joined to 2300', '1000A_submitter_edi_contact_information joined to transaction', 'Repetitions of subscriber_demographic_information_dmg05', 'Segments with diagnostics']],
  ['999', contexts, ['Rows of 2000', '2110 joined to 2100', '2110_element_context joined to 2110', 'Repetitions of business_unit_identifier_ctx01', 'Segments with diagnostics']],
  ['271', eligibility, ['Rows of 2110C', '2110C joined to 2000C', '2000C_subscriber_trace_number joined to 2000C', 'Segments with diagnostics']],
  ['834', enrollment, ['Rows of 1000C', '2310 joined to 2300', '1000C joined to transaction', 'Repetitions of member_demographics_dmg05', 'Segments with diagnostics']],
] as const;
const MASKS = ['shown', 'masked'] as const;
const CASES = FIXTURES.flatMap(([set, url, labels]) => MASKS.map((mask) => ({ set, url, labels, mask })));
// An example over a list or over the diagnostics gives no row when the file holds none of them.
const mayBeEmpty = /^(Repetitions of|Segments with diagnostics$)/;

test.each(CASES)('the examples of the $set are made from its tables and run over the file read $mask, and those of its rows give rows', async ({ set, url, labels, mask }) => {
  const { session, file } = await opened(url, mask);
  const examples = examplesOf(await file.repository.schema());
  const answers: [string, QueryAnswer][] = [];
  for (const { label, statement } of examples) answers.push([label, await file.repository.freeQuery(statement).answer]);
  await session.close();
  expect([file.facts.summary.transactionSet, examples.map(({ label }) => label)]).toEqual([set, labels]);
  const read = answers.filter(([, answer]) => answer.kind === 'rows' && answer.extent.kind === 'whole' && answer.columns.every(({ cells }) => cells.kind === 'read'));
  expect(read.map(([label]) => label)).toEqual(labels);
  const empty = answers.filter(([label, answer]) => !mayBeEmpty.test(label) && !(answer.kind === 'rows' && answer.rowCount > 0));
  expect(empty.map(([label]) => label)).toEqual([]);
});

const statementOf = async (file: LoadedFile, label: string): Promise<string> =>
  examplesOf(await file.repository.schema()).find((example) => example.label === label)?.statement ?? expect.unreachable(`no example ${label}`);
const readOf = (answer: QueryAnswer) => (answer.kind === 'rows' ? answer.columns.map(({ cells }) => (cells.kind === 'read' ? cells.value : [])) : []);

test('each service line of the 837P joins the claim that holds it, with its code and charge', async () => {
  const { session, file } = await opened(claims, 'shown');
  const answer = await file.repository.freeQuery(await statementOf(file, 'Service lines and their claim')).answer;
  await session.close();
  expect(readOf(answer).slice(1)).toEqual([['CLAIM0902A', 'CLAIM0902B', 'CLAIM0902B'], ['99213', '99212', '90460'], ['100.00', '80.00', '30.00']]);
});

test("the repetitions of a 999's CTX01 come one per row, its components as columns", async () => {
  const { session, file } = await opened(contexts, 'shown');
  const answer = await file.repository.freeQuery(await statementOf(file, 'Repetitions of business_unit_identifier_ctx01')).answer;
  await session.close();
  expect(readOf(answer)).toEqual([[1n, 1n], ['CLM01', 'SVC02'], ['TESTCLAIM01', 'TESTLINE02']]);
});

test.each(FIXTURES)('every table of an %s, and every column of it, is read by the name the list shows', async (_set, url) => {
  const { session, file } = await opened(url, 'masked');
  const { tables } = await file.repository.schema();
  const refused: string[] = [];
  for (const { name, columns } of tables) {
    const answer = await file.repository.freeQuery(`SELECT ${columns.map((column) => sqlName(column.name)).join(', ')} FROM ${sqlName(name)} LIMIT 0`).answer;
    if (answer.kind !== 'rows') refused.push(`${name}: ${JSON.stringify(answer)}`);
  }
  await session.close();
  expect(refused).toEqual([]);
});

const megabytes = async (): Promise<number> => Number((await engine.run('SELECT sum(memory_usage_bytes) FROM duckdb_memory()', [])).rows[0]?.[0]) / 1e6;

test.each([false, true])('on the united sample (masked %s), opening the SQL names and running the examples keeps the engine memory', async (masked) => {
  const { session, file } = await opened(united, masked ? 'masked' : 'shown');
  const before = await megabytes();
  const listing = performance.now();
  await file.repository.schema();
  const first = Math.round(performance.now() - listing);
  const times: Record<string, number[]> = {};
  for (const { label, statement } of [...examplesOf(await file.repository.schema()), { label: 'capped elements', statement: 'SELECT * FROM elements' }]) {
    times[label] = [];
    for (let round = 0; round < 3; round += 1) {
      const started = performance.now();
      expect((await file.repository.freeQuery(statement).answer).kind).toBe('rows');
      times[label]?.push(Math.round(performance.now() - started));
    }
  }
  const after = await megabytes();
  console.info(`masked ${masked}: first open ${first} ms, memory ${before.toFixed(2)} MB before and ${after.toFixed(2)} MB after, times ${JSON.stringify(times)}`);
  expect(after - before).toBeLessThan(1);
  await session.close();
});
