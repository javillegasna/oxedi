// The build-time feature flags' type: the build defines each flag of src/flags.json as a constant,
// never read at run time, so the code behind a flag that is off is not in the bundle.
import type file from './flags.json';

/** The flags flags.json names: a flag it does not name is a compile error. */
export type Flag = keyof typeof file;

type Camel<S extends string> = S extends `${infer Head}-${infer Tail}` ? `${Head}${Capitalize<Camel<Tail>>}` : S;

declare global {
  /** Each flag as a compile-time constant, its name in camel case; a cut point reads only this. */
  const __OXEDI_FLAG__: { readonly [F in Flag as Camel<F>]: boolean };
}
