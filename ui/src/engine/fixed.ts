// The in-memory adapter of Queries, for tests and stories: fixed answers by SQL text.
import { QueryError } from './port.ts';
import type { Queries, Rows, SqlValue } from './port.ts';

/** The rows of one query, or a function of its bound values. */
export type Answer = Rows | ((params: readonly SqlValue[]) => Rows);

/** Answers each query whose text it was given, and refuses any other. */
export class FixedQueries implements Queries {
  readonly #answers: ReadonlyMap<string, Answer>;

  constructor(answers: Readonly<Record<string, Answer>>) {
    this.#answers = new Map(Object.entries(answers));
  }

  async run(sql: string, params: readonly SqlValue[]): Promise<Rows> {
    const answer = this.#answers.get(sql);
    if (answer === undefined) {
      const known = [...this.#answers.keys()].map((text) => JSON.stringify(text)).join(', ');
      throw new QueryError(sql, 'FixedQueries has no answer for this query', `add it to the answers, which hold ${known}`);
    }
    return typeof answer === 'function' ? answer(params) : answer;
  }
}
