/**
 * Waiting for a state of the screen, for what is done beside it and must not come in its middle.
 */

/** Resolves once `read`, which reads states of the screen, gives true. */
export function until(read: () => boolean): Promise<void> {
  return new Promise((resolve) => {
    const stop = $effect.root(() => {
      $effect(() => {
        if (read()) {
          resolve();
          // An effect cannot take away the root it runs in while it runs.
          queueMicrotask(() => stop());
        }
      });
    });
  });
}
