/**
 * When the logo that says "wait" is shown (IDY-3.3): only once a wait has lasted 400 ms, and then
 * for at least 500 ms, so that it never blinks. What was waited for is drawn at once, under it.
 */

/** How long a wait lasts before the logo is shown, in milliseconds. */
export const WAIT_BEFORE = 400;

/** How long the logo stays at least once it is shown, in milliseconds. */
export const WAIT_AT_LEAST = 500;

/** What is waited for: Ceyx opens, or it leaves for the sign-in page (IDY-3.2). */
export type Waited = "opening" | "leaving";

/** The logo in the page. */
export interface ShownWait {
  /** It leaves, over what is drawn under it. */
  readonly leave: () => void;
  /** It is gone at once. */
  readonly remove: () => void;
}

/** A wait: what ends it. */
export interface Wait {
  /** What was waited for is there: the logo leaves once it was shown long enough. */
  readonly end: () => void;
  /** Nothing is waited for any more, and nothing is left of it. */
  readonly stop: () => void;
}

/**
 * A wait that begins now. `after` resolves some milliseconds later, never when its signal is
 * aborted, and `show` puts the logo in the page.
 */
export function beginWait(
  after: (milliseconds: number, signal: AbortSignal) => Promise<void>,
  show: () => ShownWait,
): Wait {
  const waiting = new AbortController();
  const { signal } = waiting;
  let shown: ShownWait | undefined;
  let stayed: Promise<void> = Promise.resolve();
  /** Runs `next` after `milliseconds`, unless the wait stopped. */
  const once = async (milliseconds: number, next: () => void): Promise<void> => {
    try {
      await after(milliseconds, signal);
    } catch {
      return;
    }
    if (!signal.aborted) {
      next();
    }
  };
  void once(WAIT_BEFORE, () => {
    shown = show();
    stayed = once(WAIT_AT_LEAST, () => undefined);
  });
  return {
    end: () => {
      const logo = shown;
      if (logo === undefined) {
        waiting.abort();
        return;
      }
      void stayed.then(() => {
        if (!signal.aborted) {
          logo.leave();
        }
      });
    },
    stop: () => {
      waiting.abort();
      shown?.remove();
    },
  };
}
