/**
 * Whether the server that answers is read-only (REL-6.3, REL-6.4), as the browser hears it: the
 * event `read_only_changed`, the first of every stream, says it; and an act refused with
 * `CYX_STO_READ_ONLY` says so at once. Another server than the one that holds the stream may have
 * refused it, so what a refusal said goes with the next event that says that the server writes, or
 * with the next act a server accepts.
 */
import type { Outcome } from "../../server_client";
import type { EventDocument } from "../../server_client/calls/index";

/** The code of an act refused by a server that is read-only (STO-11.3). */
const READ_ONLY = "CYX_STO_READ_ONLY";

/** The event that says the mode of the server that holds the stream (CON-14.9). */
const CHANGED = "read_only_changed";

/** The read-only mode of the server that answers, as the frame draws it. */
export class ReadOnlyMode {
  /** What the last event of the stream said; at the start, that the server writes. */
  #isTold = $state(false);
  /** Whether an act was refused since, and none accepted. */
  #isRefused = $state(false);

  /** Whether the line of REL-6.3 is shown. */
  get shown(): boolean {
    return this.#isTold || this.#isRefused;
  }

  /** Hears `event` of the stream, in the order the stream sent it. */
  heard(event: EventDocument): void {
    if (event.event === CHANGED) {
      this.#isTold = event.read_only === true;
      this.#isRefused &&= this.#isTold;
    }
  }

  /** Hears the outcome of an act that writes; one that no server answered says nothing. */
  acted(outcome: Outcome): void {
    if (outcome.kind === "answer") {
      this.#isRefused = false;
    } else if (outcome.kind === "error" && outcome.error.error.code === READ_ONLY) {
      this.#isRefused = true;
    }
  }
}
