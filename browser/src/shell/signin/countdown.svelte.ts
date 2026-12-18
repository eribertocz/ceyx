/**
 * The wait of "Too many attempts" (SGN-10.1, NAV-13.2): the seconds left, counting down by one
 * each second until 0. Each step waits on a timer and never reads the clock (ENG-4.2).
 */

/** The length of one step of the count, in milliseconds. */
const SECOND = 1000;

/** The seconds left of a wait, counting down once started. */
export class Countdown {
  #seconds: number = $state(0);

  #timer: ReturnType<typeof setTimeout> | undefined;

  /** A wait of `seconds`. */
  constructor(seconds: number) {
    this.#seconds = seconds;
  }

  /** The seconds left. */
  get seconds(): number {
    return this.#seconds;
  }

  /** Starts counting down; returns what stops it. */
  start(): () => void {
    this.#next();
    return () => {
      clearTimeout(this.#timer);
    };
  }

  #next(): void {
    if (this.#seconds <= 0) {
      return;
    }
    this.#timer = setTimeout(() => {
      this.#seconds -= 1;
      this.#next();
    }, SECOND);
  }
}
