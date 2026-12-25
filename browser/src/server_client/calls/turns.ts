/**
 * The reading of a long answer in turns (PRF-3.26, UXQ-1.3): between two of them the page does what
 * waits, so that no press is behind a read. What a turn holds is counted and never timed, so the
 * same answer is read the same way every time (ENG-4.1).
 */

import { movementsOf, onceStill } from "../../design_layer";

/** The most bytes of an answer read in one turn; a longer one gives way before it is checked. */
export const BYTES_AT_ONCE = 16_384;

/** The most items of a page read in one turn. */
export const ITEMS_AT_ONCE = 25;

/** The scheduler of a browser that has one. */
interface MaybeScheduler {
  readonly scheduler?: Partial<Scheduler>;
}

/**
 * The longest an answer waits for a movement to end, in milliseconds (UXQ-5.2): to draw it in the
 * middle would stop the movement for a moment.
 */
const LONGEST_WAIT = 250;

/** The page, where there is one. */
interface MaybePage {
  readonly document?: Document;
}

/** Whether something moves on `page` that the person sees: a hidden page paints nothing. */
function isMoving(page: Document | undefined): page is Document {
  return page?.visibilityState === "visible" && movementsOf(page).length > 0;
}

/** Resolves after the next paint of `page`, or once nobody sees it, as then it paints nothing. */
function nextPaint(page: Document): Promise<void> {
  return new Promise((resolve) => {
    const go = (): void => {
      page.removeEventListener("visibilitychange", go);
      setTimeout(resolve);
    };
    page.addEventListener("visibilitychange", go);
    requestAnimationFrame(go);
  });
}

/** Resolves in a task after the work that waits already, a press before anything else. */
function nextTask(): Promise<void> {
  const { scheduler }: MaybeScheduler = globalThis;
  return (
    scheduler?.yield?.() ??
    new Promise((resolve) => {
      setTimeout(resolve);
    })
  );
}

/** The turns in which one answer is read, from when it arrived. */
export class Turns {
  /** Whether the answer waited for a movement: it does once. */
  #hasWaited = false;

  /**
   * Waits until nothing moves, or the person presses something, or `LONGEST_WAIT` passes, once for
   * the answer; not at all when nothing moves (UXQ-5.2).
   */
  async still(): Promise<void> {
    const { document: page }: MaybePage = globalThis;
    if (this.#hasWaited || !isMoving(page)) {
      return;
    }
    this.#hasWaited = true;
    await new Promise<void>((resolve) => {
      setTimeout(resolve, LONGEST_WAIT);
      onceStill(page, () => void nextPaint(page).then(resolve));
    });
  }

  /**
   * Lets the page do what waits, and then goes on. While something moves it goes on once that ended
   * or, for an answer that waited long enough, after the next paint: turns that follow one another
   * without one would hold the movement (UXQ-5.3).
   */
  async giveWay(): Promise<void> {
    await this.still();
    const { document: page }: MaybePage = globalThis;
    await (isMoving(page) ? nextPaint(page) : nextTask());
  }
}
