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
