/**
 * The reading of a long answer in turns (PRF-3.26, UXQ-1.3): between two of them the page does what
 * waits, so that no press is behind a read. What a turn holds is counted and never timed, so the
 * same answer is read the same way every time (ENG-4.1).
 */

/** The most bytes of an answer read in one turn; a longer one gives way before it is checked. */
export const BYTES_AT_ONCE = 16_384;

/** The most items of a page read in one turn. */
export const ITEMS_AT_ONCE = 25;

/** The scheduler of a browser that has one. */
interface MaybeScheduler {
  readonly scheduler?: Partial<Scheduler>;
}

/**
 * Lets the page do what waits, a press before anything else, and then goes on. A browser without a
 * scheduler goes on after what already waits, in the order it came.
 */
export function giveWay(): Promise<void> {
  const { scheduler }: MaybeScheduler = globalThis;
  return (
    scheduler?.yield?.() ??
    new Promise((resolve) => {
      setTimeout(resolve);
    })
  );
}
