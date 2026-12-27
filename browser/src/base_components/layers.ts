/**
 * The chunk of what opens over the page (`opened.ts`, UXQ-6.3), asked for once the application is
 * drawn, so that the first press that opens a menu or a list waits for no file.
 */

/** Asks for it; when it cannot be loaded now, the press that opens it asks again. */
export function prepareLayers(): void {
  import("./opened").catch(() => undefined);
}
