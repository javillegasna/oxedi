// The SQL view: a person's own statement over the loaded file's tables, run in this page by the engine,
// its result in a grid, cut at the row cap, cancellable, and exported as CSV.
import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import '../../../components/ox-button/ox-button.ts';
import '../../../components/ox-data-grid/ox-data-grid.ts';
import '../../../components/ox-sql-editor/ox-sql-editor.ts';
import type { QueryAnswer, RunningQuery, Schema } from '../../../engine/index.ts';
import { NO_COUNT, NO_FILE, ViewMemory, isLoaded, readFailed } from '../../frame-data.ts';
import type { ViewRow, ViewedFile } from '../../frame-data.ts';
import { examplesOf } from './examples.ts';
import type { Example } from './examples.ts';
import { csvOf, gridColumnOf, refusalsOf, rowsLine, textAt } from './result.ts';
import type { Rows } from './result.ts';
import { schemaList } from './schema-list.ts';
import type { Tables } from './schema-list.ts';
import styles from './sql-view.css?inline';

/** Where the statement is: none run yet, running since a moment, answered in a time, or failed with the reason. */
type Run =
  | { readonly kind: 'idle' }
  | { readonly kind: 'running'; readonly running: RunningQuery }
  | { readonly kind: 'answered'; readonly answer: QueryAnswer; readonly milliseconds: number }
  | { readonly kind: 'failed'; readonly reason: string };

const IDLE: Run = { kind: 'idle' };
const VIEW_ID = 'sql';
const examplesFor = (tables: Tables): readonly Example[] => (tables.kind === 'read' ? examplesOf(tables.schema) : []);
// An editor with no text of the person's starts with the first example, once the tables are read.
const started = (statement: string, tables: Tables): string => (statement === '' ? (examplesFor(tables)[0]?.statement ?? '') : statement);
const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

function saveCsv(rows: Rows): void {
  const url = URL.createObjectURL(new Blob([csvOf(rows)], { type: 'text/csv;charset=utf-8' }));
  const link = Object.assign(document.createElement('a'), { href: url, download: 'result.csv' });
  link.click();
  // The download has its own reference once it starts; the URL is freed after this task.
  setTimeout(() => URL.revokeObjectURL(url));
}

/** The SQL view of a loaded file: an editor, the tables a statement reads, examples, and the result. */
export class OxediSqlView extends LitElement {
  static override properties = { file: { attribute: false }, memory: { attribute: false }, statement: { state: true }, tables: { state: true }, run: { state: true } };

  // A getter, so that loading the module runs nothing: the view is defined on first use.
  static override get styles() {
    return unsafeCSS(styles);
  }

  declare file: ViewedFile;
  /** Where the person's text is kept for the open file, so a mask change, which rebuilds the view, keeps it. */
  declare memory: ViewMemory;
  private declare statement: string;
  private declare tables: Tables;
  private declare run: Run;

  constructor() {
    super();
    this.file = NO_FILE;
    this.memory = new ViewMemory();
    this.statement = '';
    this.tables = { kind: 'loading' };
    this.run = IDLE;
  }

  protected override willUpdate(changed: PropertyValues): void {
    if (changed.has('memory')) {
      const kept = this.memory.text(VIEW_ID);
      this.statement = kept.kind === 'kept' ? kept.text : '';
    }
    if (changed.has('tables')) this.statement = started(this.statement, this.tables);
    if (changed.has('statement')) this.memory.keep(VIEW_ID, this.statement);
    if (!changed.has('file')) return;
    if (this.run.kind === 'running') this.run.running.cancel();
    this.run = IDLE;
    this.tables = { kind: 'loading' };
    this.#readTables();
  }

  override render(): TemplateResult {
    return html`<div class="sql">
      <div class="side">
        <h2>Tables</h2>
        ${schemaList(this.tables)}
        <h2>Examples</h2>
        <div class="examples">${examplesFor(this.tables).map(({ label, statement }) => html`<ox-button size="sm" title=${label} @click=${() => (this.statement = statement)}>${label}</ox-button>`)}</div>
      </div>
      <div class="main">
        <ox-sql-editor label="SQL statement" .value=${this.statement}
          @oxedi-statement-change=${(event: CustomEvent<{ readonly statement: string }>) => (this.statement = event.detail.statement)}
          @oxedi-run=${() => this.#start()}></ox-sql-editor>
        ${this.#bar()}
        <div class="result">${this.#result()}</div>
      </div>
    </div>`;
  }

  #bar(): TemplateResult {
    const { run } = this;
    const rows = run.kind === 'answered' && run.answer.kind === 'rows' && run.answer.rowCount > 0 ? run.answer : undefined;
    return html`<div class="bar">
      <span class="where">DuckDB, in this page</span>
      ${rows === undefined ? '' : html`<ox-button size="sm" @click=${() => saveCsv(rows)}>Export CSV</ox-button>`}
      ${run.kind === 'running'
        ? html`<ox-button size="sm" @click=${() => run.running.cancel()}>Cancel</ox-button>`
        : html`<ox-button size="sm" variant="primary" ?disabled=${this.statement.trim() === ''} @click=${() => this.#start()}>Run <kbd>Ctrl Enter</kbd></ox-button>`}
    </div>`;
  }

  #result(): TemplateResult {
    const { run } = this;
    switch (run.kind) {
      case 'idle':
        return html`<p class="note">Write a statement over the tables beside it, then run it with Run or Control+Enter.</p>`;
      case 'running':
        return html`<p class="note" role="status">Running the statement…</p>`;
      case 'failed':
        return readFailed(`The statement did not run: ${run.reason}`);
      case 'answered':
        return this.#answer(run.answer, run.milliseconds);
    }
  }

  #answer(answer: QueryAnswer, milliseconds: number): TemplateResult {
    switch (answer.kind) {
      case 'cancelled':
        return html`<p class="note" role="status">The statement was cancelled.</p>`;
      case 'refused':
        return html`<pre class="refusal" role="alert">${answer.message}</pre>`;
      case 'rows':
        return html`<p class="note" role="status">${rowsLine(answer, milliseconds)}</p>
          ${refusalsOf(answer).map((reason) => html`<p class="note">A column is not shown: ${reason}</p>`)}
          ${answer.columns.length === 0
            ? ''
            : html`<ox-data-grid label="Result" .columns=${answer.columns.map(gridColumnOf)} .rowCount=${answer.rowCount}
                .cell=${(row: number, column: number) => textAt(answer, row, column)}></ox-data-grid>`}`;
    }
  }

  #readTables(): void {
    const { file } = this;
    if (!isLoaded(file)) return;
    file.repository.schema().then(
      (schema: Schema) => {
        if (this.file === file) this.tables = { kind: 'read', schema };
      },
      (error: unknown) => {
        if (this.file === file) this.tables = { kind: 'failed', reason: reasonOf(error) };
      },
    );
  }

  // One statement at a time; its answer lands only while the same file is shown, and the tables are read again after it.
  #start(): void {
    const { file, statement } = this;
    if (!isLoaded(file) || this.run.kind === 'running' || statement.trim() === '') return;
    const started = performance.now();
    const running = file.repository.freeQuery(statement);
    this.run = { kind: 'running', running };
    running.answer.then(
      (answer) => this.#landed(file, { kind: 'answered', answer, milliseconds: performance.now() - started }),
      (error: unknown) => this.#landed(file, { kind: 'failed', reason: reasonOf(error) }),
    );
  }

  #landed(file: ViewedFile, run: Run): void {
    if (this.file !== file) return;
    this.run = run;
    this.#readTables();
  }
}

/** Defines the view's element; the row calls it when it first renders, and the stories call it before theirs. */
export function defineSqlView(): void {
  if (!customElements.get('oxedi-sql-view')) customElements.define('oxedi-sql-view', OxediSqlView);
}

export const SQL_VIEW: ViewRow = {
  id: VIEW_ID,
  label: 'SQL',
  count: () => NO_COUNT,
  render: ({ file, memory }) => {
    defineSqlView();
    return html`<oxedi-sql-view .file=${file} .memory=${memory}></oxedi-sql-view>`;
  },
};

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-sql-view': OxediSqlView;
  }
}
