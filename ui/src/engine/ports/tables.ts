// The port that reads a registered file into tables under a mask and hands out its repository.
import type { FileHandle } from './files.ts';
import type { FileFacts, FileRepository } from './repository.ts';

/** The key a masked build hides patient data with, given only as the value the engine takes. */
export interface MaskSecret {
  sqlValue(): string;
}

/** Patient data as the file holds it, or masked with a key. */
export type Mask = { readonly kind: 'shown' } | { readonly kind: 'masked'; readonly key: MaskSecret };

/** A build's result: the facts read from the tables, and the repository that reads them. */
export interface Built {
  readonly facts: FileFacts;
  readonly repository: FileRepository;
}

/** Builds one file's tables at a time; its caller runs one build or drop at a time. */
export interface FileTables {
  /**
   * Builds the tables of `handle` under `mask`, replacing any built before. The repository refuses
   * every call once `live` says false.
   */
  build(handle: FileHandle, mask: Mask, live: () => boolean): Promise<Built>;
  /** Drops every table it built; with none built it does nothing. */
  drop(): Promise<void>;
}
