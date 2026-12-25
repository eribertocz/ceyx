/**
 * What moves on a page now (UXQ-5.3): work in the middle of a movement is done in shorter tasks, or
 * waits for its end. A mark of waiting turns without end, so it is no movement to wait for.
 */

/** Whether `animation` moves something now, and ends. */
function isRunning(animation: Animation): boolean {
  return (
    animation.playState === "running" && animation.effect?.getComputedTiming().endTime !== Infinity
  );
}

/** The movements of `page` that run now, but for the marks of waiting. */
export function movementsOf(page: Partial<Document>): readonly Animation[] {
  return (page.getAnimations?.() ?? []).filter(isRunning);
}

/** What a person does that ends a wait for a movement. */
const PRESSES = ["pointerdown", "keydown", "wheel"] as const;

/**
 * Runs `act` once nothing of `page` moves any more, or as soon as the person presses
 * something or scrolls; at once when nothing moves. The returned function cancels it.
 */
export function onceStill(page: Document, act: () => void): () => void {
  if (movementsOf(page).length === 0) {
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
    window.addEventListener(press, go, { capture: true, passive: true, signal: waiting.signal });
  }
  const ended = new Set<Animation>();
  const wait = (): void => {
    const moving = movementsOf(page).filter((animation) => !ended.has(animation));
    if (moving.length === 0 || waiting.signal.aborted) {
      go();
      return;
    }
    for (const animation of moving) {
      ended.add(animation);
    }
    // One that is cancelled ends as one that finished does; another may have started meanwhile.
    void Promise.allSettled(moving.map((animation) => animation.finished)).then(wait);
  };
  wait();
  return () => {
    waiting.abort();
  };
}
