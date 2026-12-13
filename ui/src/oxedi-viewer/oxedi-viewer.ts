import { LitElement, html, nothing, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import tokens from '../tokens.css?inline';
import styles from './oxedi-viewer.css?inline';
import { oneOf } from '../components/checks.ts';
import { FileSession, SqlFileTables } from '../engine/host.ts';
import type { EngineUrls } from '../engine/host.ts';
import { baseOf } from './base.ts';
import { duckDbPorts } from './duckdb-ports.ts';
import { FileError } from '../engine/index.ts';
import type { FileRepository, MaskKind } from '../engine/index.ts';
import { DeferredEngine } from './deferred-engine.ts';
import { FIRST_TAB, tabIdOf } from './frame-data.ts';
import type { TabId } from './frame-data.ts';
import { dropVeil, dropVeilStyles } from './components/drop-veil/drop-veil.ts';
import { frame, frameStyles } from './components/frame/frame.ts';
import { intakeCard, intakeStyles, problem, waiting } from './components/intake/intake.ts';
import { question, questionStyles } from './components/question/question.ts';
import { SAMPLE_NAME, sampleFile } from './sample.ts';
import { PageCacheController } from './page-cache-controller.ts';
import { NOTHING, transition } from './selection.ts';
import type { Selection, SelectionEvent } from './selection.ts';
import type { MakePorts, Ports } from './deferred-engine.ts';
import { StateController } from './state-controller.ts';
import { baseProblem, eventsOf, viewOf } from './view.ts';
import type { ErrorDetail, LoadedDetail, View, ViewerEvent } from './view.ts';

export { duckDbPorts };
export type { ErrorDetail, LoadedDetail, MakePorts, Ports };

const MASKS = ['masked', 'shown'] as const satisfies readonly MaskKind[];
const FAILED: Record<'engine' | 'file', string> = { engine: 'The engine did not start', file: 'The file was not read' };

const stopErrorOf = (error: unknown): Error =>
  error instanceof Error ? error : new Error(`the engine was not stopped: ${String(error)} · reload the page`);


/**
 * Opens one X12 file in DuckDB-WASM, served from `engine-base`, and shows what the engine read of it.
 *
 * @attr engine-base - The same-origin folder that serves the engine, such as `/engine/`; required.
 * @fires oxedi-loaded - A file was read; `detail` holds its name, size and facts.
 * @fires oxedi-error - engine-base, the engine or the file failed; `detail` holds where and the message.
 * @csspart intake - The card that takes a file: choose one, drop one, or try the sample.
 * @csspart drop-veil - What covers the element while a file is dragged over it.
 * @csspart status - The line that says what runs.
 * @csspart question - The question before a large file is read.
 * @csspart frame - The frame around a loaded file: its title bar, views and status bar.
 * @csspart title-bar - The open file with its size and Close, and the mask's switch.
 * @csspart side-panel - The file's facts beside the Loops view.
 * @csspart status-bar - The facts in short, the mask's state and the selected place.
 */
export class OxediViewer extends LitElement {
  static override properties = {
    mask: { reflect: true },
  };

  // engine-base is read from the attribute itself, so a missing one is told apart from an empty one.
  static override get observedAttributes(): string[] {
    return [...super.observedAttributes, 'engine-base'];
  }

  static override styles = [unsafeCSS(tokens), ...frameStyles, intakeStyles, questionStyles, dropVeilStyles, unsafeCSS(styles)];

  /** `'masked'` hides patient data, `'shown'` shows it; any other value becomes `'masked'`. */
  declare mask: MaskKind;
  /** The seam the engine is built through when a file opens; stories give it in-memory ports. */
  makePorts: MakePorts = duckDbPorts;

  readonly #engine = new DeferredEngine(() => this.#ports());
  readonly #session = new FileSession(this.#engine, new SqlFileTables(this.#engine), (error) => this.#engineFailed(error));
  readonly #engineState = new StateController(this, this.#engine);
  readonly #fileState = new StateController(this, this.#session);
  readonly #pages = new PageCacheController(this, (range) => this.#repository().segments(range));
  #announced: View = { kind: 'empty' };
  #tab: TabId = FIRST_TAB;
  #veil: 'hidden' | 'shown' = 'hidden';
  #selection: Selection = NOTHING;
  #tearing: Promise<void> = Promise.resolve();

  constructor() {
    super();
    this.mask = 'masked';
    this.addEventListener('dragenter', (event) => this.#dragged(event));
  }

  /** Opens `file`, replacing the one open; a Blob that is no File needs its `name`. */
  open(file: File): Promise<void>;
  open(file: Blob, name: string): Promise<void>;
  async open(file: Blob, name = file instanceof File ? file.name : 'file'): Promise<void> {
    this.#urls();
    await this.#tearing;
    this.#fileClosed();
    await this.#session.open(name, file);
  }

  /** Reads the large file that waits for an answer. */
  confirm(): Promise<void> {
    return this.#session.confirm();
  }

  cancel(): Promise<void> {
    return this.#session.cancel();
  }

  close(): Promise<void> {
    this.#fileClosed();
    return this.#session.close();
  }

  // A move in the page disconnects and connects again in one task: only a removal tears down.
  override disconnectedCallback(): void {
    super.disconnectedCallback();
    queueMicrotask(() => {
      if (!this.isConnected) void this.#teardown();
    });
  }

  // A new engine-base closes the file and stops the engine; the next load builds it from the new value.
  override attributeChangedCallback(name: string, old: string | null, value: string | null): void {
    super.attributeChangedCallback(name, old, value);
    if (name !== 'engine-base') return;
    void this.#teardown();
    this.requestUpdate();
  }

  protected override willUpdate(changed: PropertyValues<this>): void {
    this.mask = oneOf(this.mask, MASKS, 'masked');
    if (changed.has('mask')) this.#maskChanged();
    // The cache is emptied and the session set loading in one task, so a loaded view means its mask applies.
    if (this.#view().kind === 'loaded' && !this.#pages.cache.ready) this.#pages.fileReady();
  }

  protected override updated(): void {
    const view = this.#view();
    for (const event of eventsOf(this.#announced, view)) this.#dispatch(event);
    this.#announced = view;
  }

  override render(): TemplateResult {
    return html`${this.#shown()}${this.#veil === 'shown' ? dropVeil({ onLeave: () => this.#showVeil('hidden'), onFiles: this.#openFirst }) : nothing}`;
  }

  #shown(): TemplateResult {
    const view = this.#view();
    switch (view.kind) {
      case 'misconfigured':
        return problem('The viewer cannot reach its engine', view.message);
      case 'empty':
        return this.#intake();
      case 'starting':
        return waiting(`Starting the engine to read ${view.name}…`);
      case 'too-large':
        return question({ ...view, onConfirm: () => void this.confirm(), onCancel: () => void this.cancel() });
      case 'loading':
        return waiting(`Reading ${view.name}…`);
      case 'loaded':
        return frame({
          ...view,
          tab: this.#tab,
          selection: this.#selection,
          onMask: this.#setMask,
          onClose: () => void this.close(),
          pages: this.#pages.cache,
          onTab: (name) => this.#chooseTab(name),
          onShown: (first, last) => this.#pages.shown(first, last),
          onSelect: (segment) => this.#select({ kind: 'select', selection: { kind: 'segment', segment } }),
        });
      case 'failed':
        return html`${problem(FAILED[view.where], view.message)}${this.#intake()}`;
    }
  }

  #view(): View {
    return viewOf(baseOf(this.getAttribute('engine-base'), location.href), this.#engineState.state, this.#fileState.state);
  }

  #repository(): FileRepository {
    const file = this.#fileState.state;
    if (file.kind !== 'loaded') throw new FileError('the segments were not read', `the file is ${file.kind}`, 'open a file and wait for it to load');
    return file.file.repository;
  }

  #urls(): EngineUrls {
    const base = baseOf(this.getAttribute('engine-base'), location.href);
    if (base.kind === 'urls') return base.urls;
    throw new Error(baseProblem(base));
  }

  #ports(): Ports {
    return this.makePorts(this.#urls(), (error) => this.#engineFailed(error));
  }

  // Teardowns run in order and an open waits for them, so none stops an engine a later open built;
  // each link ends settled, a failure reported as the engine's, so no later link inherits it.
  #teardown(): Promise<void> {
    this.#tearing = this.#tearing
      .then(async () => {
        this.#fileClosed();
        await this.#session.close();
        await this.#engine.stop();
      })
      .catch((error: unknown) => this.#engineFailed(stopErrorOf(error)));
    return this.#tearing;
  }

  // A closed or newly opened file clears the selection and empties the page cache.
  #fileClosed(): void {
    this.#select({ kind: 'file-closed' });
    this.#pages.fileClosed();
  }

  // Runs during willUpdate, so the selection changes without asking for another update; the session
  // moves to loading at once, before any page can be asked for.
  #maskChanged(): void {
    this.#selection = transition(this.#selection, { kind: 'mask-changed' });
    this.#pages.maskChanged();
    void (this.mask === 'masked' ? this.#session.mask() : this.#session.unmask());
  }

  #select(event: SelectionEvent): void {
    this.#selection = transition(this.#selection, event);
    this.requestUpdate();
  }

  #chooseTab(name: string): void {
    this.#tab = tabIdOf(name, this.#tab);
    this.#select({ kind: 'tab-changed' });
  }

  #engineFailed(error: Error): void {
    this.#dispatch({ type: 'oxedi-error', detail: { where: 'engine', message: error.message } });
  }

  #dispatch({ type, detail }: ViewerEvent): void {
    this.dispatchEvent(new CustomEvent(type, { detail, bubbles: true, composed: true }));
  }

  #intake(): TemplateResult {
    return intakeCard({
      mask: this.mask,
      onMask: this.#setMask,
      onFiles: this.#openFirst,
      onSample: () => void this.open(sampleFile(), SAMPLE_NAME),
    });
  }

  readonly #setMask = (mask: MaskKind): void => {
    this.mask = mask;
  };

  readonly #openFirst = (files: readonly File[]): void => {
    this.#showVeil('hidden');
    const [file] = files;
    if (file !== undefined) void this.open(file);
  };

  // A file dragged over an element that can reach its engine shows the veil, which takes the drop.
  #dragged(event: DragEvent): void {
    if (!event.dataTransfer?.types.includes('Files') || this.#view().kind === 'misconfigured') return;
    event.preventDefault();
    this.#showVeil('shown');
  }

  #showVeil(veil: 'hidden' | 'shown'): void {
    this.#veil = veil;
    this.requestUpdate();
  }
}

if (!customElements.get('oxedi-viewer')) {
  customElements.define('oxedi-viewer', OxediViewer);
}

declare global {
  interface HTMLElementTagNameMap {
    'oxedi-viewer': OxediViewer;
  }
  interface HTMLElementEventMap {
    'oxedi-loaded': CustomEvent<LoadedDetail>;
    'oxedi-error': CustomEvent<ErrorDetail>;
  }
}
