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
