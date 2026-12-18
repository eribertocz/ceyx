/**
 * What the browser says of its connection (ERR-5.4): the events `offline` and `online` of the
 * window, and whether it was on line when the screen opened.
 */
import type { ConnectionEvent } from "./connection";

/** Where the events of the connection are heard: the window. */
export type ConnectionSource = Pick<EventTarget, "addEventListener" | "removeEventListener">;

/**
 * Tell `onEvent` each time the connection is lost or returns, at once when it is already lost
 * (`onLine` false); give what stops it.
 */
export function watchConnection(
  source: ConnectionSource,
  onLine: boolean,
  onEvent: (event: ConnectionEvent) => void,
): () => void {
  const lost = (): void => {
    onEvent("lost");
  };
  const returned = (): void => {
    onEvent("returned");
  };
  source.addEventListener("offline", lost);
  source.addEventListener("online", returned);
  if (!onLine) {
    lost();
  }
  return () => {
    source.removeEventListener("offline", lost);
    source.removeEventListener("online", returned);
  };
}
