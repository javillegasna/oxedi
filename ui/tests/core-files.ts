// Every fixture and payer sample of the core, by its path under the core's tests (`fixtures/…` or
// `samples/…`), as a URL the test server serves: what the engine's browser tests read.
export const CORE_FILES: ReadonlyArray<[string, string]> = Object.entries(
  import.meta.glob<string>(['../../crates/oxedi_core/tests/fixtures/**/*.{txt,271,277,835,837,999,rmt}', '../../crates/oxedi_core/tests/samples/*.{RMT,rmt}'], {
    query: '?url',
    import: 'default',
    eager: true,
  }),
).map(([path, url]): [string, string] => [path.slice(path.indexOf('tests/') + 'tests/'.length), url]);

/** `claims`, the text of an 837P, marked as a 270 of a guide no built-in declares: an interchange the engine reads no loop of. */
export const otherSetOf = (claims: string): Blob =>
  new Blob([claims.replaceAll('005010X222A1', '005010X279A1').replaceAll('ST*837*', 'ST*270*').replaceAll('GS*HC*', 'GS*HS*')]);

// A fixture that starts at ST, with no interchange around it, which read_x12 refuses.
export const NOT_AN_INTERCHANGE = 'fixtures/blue_cross_nc_sample.txt';
