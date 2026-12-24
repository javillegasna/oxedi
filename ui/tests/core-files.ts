// Every fixture and payer sample of the core, by its path under the core's tests (`fixtures/…` or
// `samples/…`), as a URL the test server serves: what the engine's browser tests read.
export const CORE_FILES: ReadonlyArray<[string, string]> = Object.entries(
  import.meta.glob<string>(['../../crates/oxedi_core/tests/fixtures/**/*.{txt,835,837,rmt}', '../../crates/oxedi_core/tests/samples/*.{RMT,rmt}'], {
    query: '?url',
    import: 'default',
    eager: true,
  }),
).map(([path, url]): [string, string] => [path.slice(path.indexOf('tests/') + 'tests/'.length), url]);

// A fixture that starts at ST, with no interchange around it, which read_x12 refuses.
export const NOT_AN_INTERCHANGE = 'fixtures/blue_cross_nc_sample.txt';
