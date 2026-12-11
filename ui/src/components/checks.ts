import { unsafeCSS } from 'lit';
import hidden from './visually-hidden.css?inline';

/** `value` when it is one of `allowed`, otherwise `fallback`: a value outside its union takes the default. */
export function oneOf<T extends string>(value: string, allowed: readonly T[], fallback: T): T {
  return allowed.find((item) => item === value) ?? fallback;
}

/** Says once on the console that a required input is missing, and again only after it was given. */
export class MissingInput {
  private readonly message: string;
  private reported = false;

  constructor(message: string) {
    this.message = message;
  }

  check(missing: boolean): void {
    if (missing && !this.reported) {
      console.error(this.message);
    }
    this.reported = missing;
  }
}

/** The `visually-hidden` class: text a screen reader reads and the page does not show. */
export const visuallyHidden = unsafeCSS(hidden);
