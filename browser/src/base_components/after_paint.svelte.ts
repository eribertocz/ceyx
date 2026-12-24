/**
 * Work kept for after the next paint, so that a press shows its answer first and what it opens is
 * drawn in a task of its own (UXQ-1.3, PRF-3.26): the control answers at once, however heavy the
 * menu, the dialog or the screen behind it is.
 */
import { untrack } from "svelte";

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

/** Whether `animation` moves something now, and ends: the marks of waiting turn without end. */
function isMoving(animation: Animation): boolean {
  return (
    animation.playState === "running" && animation.effect?.getComputedTiming().endTime !== Infinity
  );
}

/** What a person does that ends a wait for a movement. */
const PRESSES = ["pointerdown", "keydown", "wheel"] as const;

/**
 * Run `act` once no movement of the page runs, or as soon as the person presses something or scrolls:
 * work nobody waits for, which would take a frame of the movement (UXQ-5.3). Without a movement it
 * runs at once. The returned function cancels it.
 */
export function afterMovement(act: () => void): () => void {
  const moving = (document.getAnimations?.() ?? []).filter(isMoving);
  if (moving.length === 0) {
    act();
    return () => undefined;
  }
  const waiting = new AbortController();
  const go = (): void => {
    if (!waiting.signal.aborted) {
      waiting.abort();
      act();
    }
  };
  for (const press of PRESSES) {
    addEventListener(press, go, { capture: true, passive: true, signal: waiting.signal });
  }
  // A movement that is cancelled ends the wait as one that finished does.
  void Promise.allSettled(moving.map((animation) => animation.finished)).then(go);
  return () => {
    waiting.abort();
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
