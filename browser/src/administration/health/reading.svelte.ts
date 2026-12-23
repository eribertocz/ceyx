/**
 * The reading of Health (NAV-15.8): when the area opens and when "Refresh" is pressed, never by
 * itself. While it is read again what was read stays; a read that fails takes its place, so that an
 * old state is never shown as the present one.
 */
import type { HealthDocument } from "../../server_client/calls/administration";
import type { ServerCalls } from "../../server_client/calls/index";
import { type ShownFailure, shownFailure } from "../folders/failure";

/** Health, read or not. */
export class HealthReading {
  /** What was read; none before the first read and after one that failed. */
  health: HealthDocument | undefined = $state();
  /** What the Error state shows, when the last read failed. */
  failure: ShownFailure | undefined = $state();
  /** When it was read, in milliseconds since the epoch. */
  readAt = $state(0);
  /** Whether it is being read. */
  reading = $state(false);

  readonly #calls: ServerCalls;
  readonly #now: () => number;

  /** Health read through `calls`, at the instant `now` gives. */
  constructor(calls: ServerCalls, now: () => number) {
    this.#calls = calls;
    this.#now = now;
  }

  /** Reads it. */
  async load(): Promise<void> {
    this.reading = true;
    this.failure = undefined;
    const called = await this.#calls.administration().health("act");
    this.health = called.kind === "document" ? called.value : undefined;
    this.failure = called.kind === "document" ? undefined : shownFailure(called);
    this.readAt = this.#now();
    this.reading = false;
  }
}
