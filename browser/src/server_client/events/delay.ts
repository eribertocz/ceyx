/**
 * The delay before an event stream reconnects (CON-33.4): random from 0 to a window of
 * 10 seconds, the window doubled after each failed reconnection up to 60 seconds, and back to
 * 10 seconds once a stream opens. The random part comes from the randomness port (PRF-5.5).
 */

/** The first window, in milliseconds. */
const FIRST_WINDOW = 10_000;

/** The largest window, in milliseconds. */
const LARGEST_WINDOW = 60_000;

/** The window grows by this factor after each failure. */
const GROWTH = 2;

/** The delays of the reconnections of one stream. */
export class ReconnectionDelay {
  readonly #random: () => number;
  #window = FIRST_WINDOW;

  /** The delays drawn from `random`, a number in [0, 1). */
  constructor(random: () => number) {
    this.#random = random;
  }

  /** The delay before the next reconnection, in whole milliseconds. */
  next(): number {
    return Math.round(this.#random() * this.#window);
  }

  /** A reconnection failed: the window doubles, up to its largest. */
  failed(): void {
    this.#window = Math.min(this.#window * GROWTH, LARGEST_WINDOW);
  }

  /** A stream opened: the window is the first again. */
  opened(): void {
    this.#window = FIRST_WINDOW;
  }
}
