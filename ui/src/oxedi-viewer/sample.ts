// The sample a user can try without a file of their own: a synthetic 835 from the core's fixtures,
// whose bytes the build embeds in the bundle.
import text from '../../../crates/oxedi_core/tests/fixtures/balanced_5010_sample.txt?raw';

export const SAMPLE_NAME = 'balanced_5010_sample.txt';

/** The sample's bytes; the fixture is ASCII, so its text encodes back to the same bytes. */
export const sampleFile = (): Blob => new Blob([text]);
