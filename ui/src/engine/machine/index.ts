// The generic runner of state machines, which the engine's lifecycle and the loaded file share.
export { Machine, ReleaseError, isCurrent, releaseErrorOf, to } from './machine.ts';
export type { Move, Rules } from './machine.ts';
