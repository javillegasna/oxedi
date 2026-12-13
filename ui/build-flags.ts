// The build-time feature flags of src/flags.json as compile-time constants, `__OXEDI_FLAG__.<name>`
// with the name in camel case, so the bundler drops the code behind a flag that is off.
import { readFileSync } from 'node:fs';

const camel = (name: string): string => name.replace(/-([a-z0-9])/g, (_, letter: string) => letter.toUpperCase());

/** Vite's `define` for every flag; a value that is not a boolean stops the build, naming it. */
export function flagDefines(): Record<string, string> {
  const flags: unknown = JSON.parse(readFileSync(new URL('src/flags.json', import.meta.url), 'utf8'));
  if (typeof flags !== 'object' || flags === null) throw new Error('ui/src/flags.json is not an object of flags · write {"flag-name": false}');
  return Object.fromEntries(
    Object.entries(flags).map(([name, value]) => {
      if (typeof value !== 'boolean') throw new Error(`ui/src/flags.json: flag "${name}" is ${JSON.stringify(value)}, not true or false · set it to true or false`);
      return [`__OXEDI_FLAG__.${camel(name)}`, String(value)];
    }),
  );
}
