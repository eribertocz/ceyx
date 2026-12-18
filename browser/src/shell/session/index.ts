/**
 * The session part of the Shell in 0.2.0: the session warning and its "Continue" (SGN-4.4,
 * SGN-4.7), with the time left as text (NAV-1.6).
 */
export { eventOf } from "./event";
export { Session, type SessionOptions } from "./session.svelte";
export { default as WarningDialog } from "./WarningDialog.svelte";
export {
  MILLISECONDS_PER_SECOND,
  secondsLeftAt,
  signInAddress,
  timeLeftText,
  untilNextSecond,
  type SessionEnd,
  type Warning,
} from "./warning";
