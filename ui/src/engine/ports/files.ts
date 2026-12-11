// The port a file's bytes go through to where SQL reads them, with no engine named.

declare const registered: unique symbol;

/** The name SQL reads a registered file by; only a FileRegistry makes one, so a file's own name is never one. */
export type FileHandle = string & { readonly [registered]: true };

/** Puts a file's bytes where SQL reads them, under a handle it makes, and takes them away again. */
export interface FileRegistry {
  /** Registers `bytes`, which the registry may take over: the caller does not read them after. */
  register(bytes: Uint8Array): Promise<FileHandle>;
  release(handle: FileHandle): Promise<void>;
}

/**
 * The brand's one constructor, the module's one cast: for a FileRegistry adapter, a name it generated.
 * index.ts and host.ts do not export it, so no view or host makes a handle.
 */
export const handleOf = (name: string): FileHandle => name as FileHandle;

/** A file that was not registered, read or released: what failed, the reason, what to do. */
export class FileError extends Error {
  override readonly name = 'FileError';

  constructor(what: string, readonly reason: string, fix: string) {
    super(`${what}: ${reason} · ${fix}`);
  }
}
