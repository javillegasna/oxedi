import { LitElement, html, unsafeCSS } from 'lit';
import type { PropertyValues, TemplateResult } from 'lit';
import tokens from '../tokens.css?inline';
import styles from './oxedi-viewer.css?inline';
import { oneOf } from '../components/checks.ts';
import '../components/ox-alert/ox-alert.ts';
import '../components/ox-button/ox-button.ts';
import { DuckDbEngine, EngineBaseError, FileSession, engineUrls } from '../engine/host.ts';
import type { EngineUrls } from '../engine/host.ts';
import type { MaskKind } from '../engine/index.ts';
import { DeferredEngine } from './deferred-engine.ts';
import { FIRST_TAB, tabIdOf } from './frame-data.ts';
import type { TabId } from './frame-data.ts';
import { frame, frameStyles } from './frame.ts';
import { NOTHING, transition } from './selection.ts';
import type { Selection, SelectionEvent } from './selection.ts';
import type { MakePorts, Ports } from './deferred-engine.ts';
import { StateController } from './state-controller.ts';
import { baseProblem, eventsOf, viewOf } from './view.ts';
import type { Base, ErrorDetail, LoadedDetail, View, ViewerEvent } from './view.ts';

export type { ErrorDetail, LoadedDetail, MakePorts, Ports };

const MASKS = ['masked', 'shown'] as const satisfies readonly MaskKind[];
const FAILED: Record<'engine' | 'file', string> = { engine: 'The engine did not start', file: 'The file was not read' };

/** The production seam: DuckDB-WASM with the oxedi extension behind every port. */
export const duckDbPorts: MakePorts = (urls, releaseFailed) => {
  const engine = new DuckDbEngine(urls, releaseFailed);
  return { queries: engine, files: engine, lifecycle: engine };
};

function baseOf(value: string | null): Base {
  if (value === null) return { kind: 'absent' };
  try {
    return { kind: 'urls', urls: engineUrls(value, location.href) };
  } catch (error) {
    if (error instanceof EngineBaseError) return { kind: 'refused', message: error.message };
    throw error;
  }
}

const stopErrorOf = (error: unknown): Error =>
  error instanceof Error ? error : new Error(`the engine was not stopped: ${String(error)} · reload the page`);

const megabytes = (size: number): string => `${(size / (1024 * 1024)).toFixed(1)} MB`;

/**
 * Opens one X12 file in DuckDB-WASM, served from `engine-base`, and shows what the engine read of it.
 *
 * @attr engine-base - The same-origin folder that serves the engine, such as `/engine/`; required.
 * @fires oxedi-loaded - A file was read; `detail` holds its name, size and facts.
 * @fires oxedi-error - engine-base, the engine or the file failed; `detail` holds where and the message.
 * @csspart intake - The way to choose or drop a file.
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

  static override styles = [unsafeCSS(tokens), ...frameStyles, unsafeCSS(styles)];

  /** `'masked'` hides patient data, `'shown'` shows it; any other value becomes `'masked'`. */
  declare mask: MaskKind;
  /** The seam the engine is built through when a file opens; stories give it in-memory ports. */
  makePorts: MakePorts = duckDbPorts;

  readonly #engine = new DeferredEngine(() => this.#ports());
  readonly #session = new FileSession(this.#engine, this.#engine, (error) => this.#engineFailed(error));
  readonly #engineState = new StateController(this, this.#engine);
  readonly #fileState = new StateController(this, this.#session);
  #announced: View = { kind: 'empty' };
  #tab: TabId = FIRST_TAB;
  #selection: Selection = NOTHING;
  #tearing: Promise<void> = Promise.resolve();

  constructor() {
    super();
    this.mask = 'masked';
  }

  /** Opens `file`, replacing the one open; a Blob that is no File needs its `name`. */
  open(file: File): Promise<void>;
  open(file: Blob, name: string): Promise<void>;
  async open(file: Blob, name = file instanceof File ? file.name : 'file'): Promise<void> {
    this.#urls();
    await this.#tearing;
    this.#select({ kind: 'file-closed' });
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
    this.#select({ kind: 'file-closed' });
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
    if (!changed.has('mask')) return;
    this.#selection = transition(this.#selection, { kind: 'mask-changed' });
    void (this.mask === 'masked' ? this.#session.mask() : this.#session.unmask());
  }

  protected override updated(): void {
    const view = this.#view();
    for (const event of eventsOf(this.#announced, view)) this.#dispatch(event);
    this.#announced = view;
  }

  override render(): TemplateResult {
    const view = this.#view();
    switch (view.kind) {
      case 'misconfigured':
        return this.#problem('The viewer cannot reach its engine', view.message);
      case 'empty':
        return this.#intake();
      case 'starting':
        return this.#status(`Starting the engine to read ${view.name}…`);
      case 'too-large':
        return this.#question(view.name, view.size);
      case 'loading':
        return this.#status(`Reading ${view.name}…`);
      case 'loaded':
        return frame({
          ...view,
          tab: this.#tab,
          selection: this.#selection,
          onMask: (mask) => void (this.mask = mask),
          onClose: () => void this.close(),
          onTab: (name) => this.#chooseTab(name),
        });
      case 'failed':
        return html`${this.#problem(FAILED[view.where], view.message)}${this.#intake()}`;
    }
  }

  #view(): View {
    return viewOf(baseOf(this.getAttribute('engine-base')), this.#engineState.state, this.#fileState.state);
  }

  #urls(): EngineUrls {
    const base = baseOf(this.getAttribute('engine-base'));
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
        await this.#session.close();
        await this.#engine.stop();
      })
      .catch((error: unknown) => this.#engineFailed(stopErrorOf(error)));
    return this.#tearing;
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

  #problem(title: string, message: string): TemplateResult {
    return html`<ox-alert><span slot="title">${title}</span> ${message}</ox-alert>`;
  }

  #status(text: string): TemplateResult {
    return html`<p part="status" role="status">${text}</p>`;
  }

  #maskSwitch(): TemplateResult {
    const flip = (): void => void (this.mask = this.mask === 'masked' ? 'shown' : 'masked');
    return html`<ox-button toggle ?pressed=${this.mask === 'masked'} @click=${flip}>Mask patient data</ox-button>`;
  }

  #intake(): TemplateResult {
    const choose = (): void => this.renderRoot.querySelector('input')?.click();
    const chosen = (event: Event): void => this.#openFirst(event.target instanceof HTMLInputElement ? event.target.files : null);
    const drop = (event: DragEvent): void => {
      event.preventDefault();
      this.#openFirst(event.dataTransfer?.files ?? null);
    };
    return html`<div part="intake" @dragover=${(event: DragEvent) => event.preventDefault()} @drop=${drop}>
      <ox-button variant="primary" @click=${choose}>Open an X12 file</ox-button>
      <span>or drop one here</span>
      ${this.#maskSwitch()}
      <input type="file" hidden @change=${chosen} />
    </div>`;
  }

  #openFirst(files: FileList | null): void {
    const [file] = files ?? [];
    if (file !== undefined) void this.open(file);
  }

  #question(name: string, size: number): TemplateResult {
    return html`<div part="question" role="group" aria-label="Large file">
      <p>${name} is ${megabytes(size)}. Reading a file this large can take a while and use a lot of memory.</p>
      <ox-button variant="primary" @click=${() => void this.confirm()}>Read it</ox-button>
      <ox-button @click=${() => void this.cancel()}>Cancel</ox-button>
    </div>`;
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
