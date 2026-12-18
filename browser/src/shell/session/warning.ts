/**
 * The session warning as a value (SGN-4.7, NAV-1.6): the end it announces, the seconds the event
 * `session_ending` gave and when it arrived; the time left, counted from that arrival in whole
 * seconds; and the text that says it, `session.ending.minutes` (the whole minutes left, rounded
 * down) or, under one minute, `session.ending.seconds` (the whole seconds left).
 */
import type { TextWithArguments } from "../../base_components";

/** The end a warning announces: the idle time or the longest life (SGN-4.3). */
export type SessionEnd = "idle" | "longest";

/** A warning shown: what `session_ending` said, and when it arrived. */
export interface Warning {
  /** The end it announces. */
  readonly end: SessionEnd;
  /** The seconds left when it arrived (`detail.seconds_left`, CON-14). */
  readonly secondsLeft: number;
  /** When it arrived, in milliseconds of the monotonic clock of the page. */
  readonly arrivedAt: number;
}

/** Milliseconds in a second. */
export const MILLISECONDS_PER_SECOND = 1000;

/** Seconds in a minute. */
const SECONDS_PER_MINUTE = 60;

/** The whole seconds left of `warning` at `now`, counted from its arrival; never below 0. */
export function secondsLeftAt(warning: Warning, now: number): number {
  const elapsed = Math.floor(Math.max(0, now - warning.arrivedAt) / MILLISECONDS_PER_SECOND);
  return Math.max(0, warning.secondsLeft - elapsed);
}

/**
 * The milliseconds from `now` until the time left of `warning` next changes, or `undefined` when
 * it is at 0 and stays there (NAV-1.6).
 */
export function untilNextSecond(warning: Warning, now: number): number | undefined {
  if (secondsLeftAt(warning, now) === 0) {
    return undefined;
  }
  const elapsed = Math.max(0, now - warning.arrivedAt);
  return MILLISECONDS_PER_SECOND - (elapsed % MILLISECONDS_PER_SECOND);
}

/** The text that says `seconds` left (NAV-1.6). */
export function timeLeftText(seconds: number): TextWithArguments {
  if (seconds < SECONDS_PER_MINUTE) {
    return { key: "session.ending.seconds", arguments: { seconds: countOf(seconds) } };
  }
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  return { key: "session.ending.minutes", arguments: { minutes: countOf(minutes) } };
}

/** `count` as the argument of a `plural`. */
function countOf(count: number): { readonly count: number; readonly shown: string } {
  return { count, shown: String(count) };
}

/** The address of Sign-in that comes back to `place`, the path and query (SGN-3, SGN-4.7). */
export function signInAddress(place: string): string {
  return `/signin?place=${encodeURIComponent(place)}`;
}
