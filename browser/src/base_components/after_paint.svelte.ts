/**
 * Work kept for after the next paint, so that a press shows its answer first and what it opens is
 * drawn in a task of its own (UXQ-1.3, PRF-3.26): the control answers at once, however heavy the
 * menu, the dialog or the screen behind it is.
 */
import { untrack } from "svelte";

import { movementsOf, onceStill } from "../design_layer";

/** Run `act` once the page has painted what changed until now; the returned function cancels it. */
export function afterPaint(act: () => void): () => void {
  let task: ReturnType<typeof setTimeout> | undefined;
  if (document.visibilityState === "hidden") {
    // A page nobody sees paints nothing, so there is no answer to wait for.
    task = setTimeout(act);
    return () => clearTimeout(task);
  }
  const frame = requestAnimationFrame(() => {
    task = setTimeout(act);
  });
  return () => {
    cancelAnimationFrame(frame);
    clearTimeout(task);
  };
}

/** The longest a movement waits for what it shows, so that it answers within 100 ms (UXQ-5.2). */
const DRAWN_WITHIN = 80;

/**
 * Run `act` once what a press changed is drawn: its answer in the first paint, and what it opens in
 * the second one, or after `DRAWN_WITHIN` milliseconds. The returned function cancels it.
 */
export function afterDrawn(act: () => void): () => void {
  let cancel = (): void => undefined;
  const late = setTimeout(() => {
    cancel();
    act();
  }, DRAWN_WITHIN);
  cancel = afterPaint(() => {
    cancel = afterPaint(() => {
      clearTimeout(late);
      act();
    });
  });
  return () => {
    clearTimeout(late);
    cancel();
  };
}

/** Whether something of the page moves now: work in the middle of it is done in shorter tasks. */
export function isAnythingMoving(): boolean {
  return movementsOf(document).length > 0;
}

/**
 * Run `act` once no movement of the page runs, or as soon as the person presses something or scrolls:
 * work nobody waits for, which would take a frame of the movement (UXQ-5.3). Without a movement it
 * runs at once; after one, in a task of its own, as other work may have waited too (PRF-3.26). The
 * returned function cancels it.
 */
export function afterMovement(act: () => void): () => void {
  if (!isAnythingMoving()) {
    act();
    return () => undefined;
  }
  let cancel = onceStill(document, () => {
    cancel = afterPaint(act);
  });
  return () => {
    cancel();
  };
}

/** Whether the page is laid out, so that what is drawn takes time and has a place. */
export function isLaidOut(): boolean {
  return document.documentElement.clientHeight > 0;
}

/** A value that follows another one paint behind; it starts as `start`, or as the one it follows. */
export class Following<Value> {
  /** The value followed, as of the last paint. */
  current: Value = $state.raw() as Value;

  /** Follow what `read` gives, for as long as the component that makes it lives. */
  constructor(read: () => Value, start: Value = untrack(read)) {
    this.current = start;
    $effect(() => {
      const next = read();
      return untrack(() => this.current) === next
        ? undefined
        : afterPaint(() => {
            this.current = next;
          });
    });
  }
}

/**
 * Whether what fades in as a whole, such as a list, is kept as a layer of its own: from when it comes
 * until nothing moves any more. Its fade is shorter than the movement beside it, such as the mark that
 * slides to "Cards": made part of the page again when it ends, it would be painted whole in the middle
 * of that movement (UXQ-5.3).
 */
export class Arriving {
  /** Whether it is a layer now. */
  isLayer = $state(true);

  /** Follow what comes in once `isDrawn`, for as long as the component that makes it lives. */
  constructor(isDrawn: () => boolean) {
    $effect(() => {
      if (!isDrawn()) {
        this.isLayer = true;
        return undefined;
      }
      let cancel = afterPaint(() => {
        cancel = afterMovement(() => {
          this.isLayer = false;
        });
      });
      return () => {
        cancel();
      };
    });
  }
}
