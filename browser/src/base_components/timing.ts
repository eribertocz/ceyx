/**
 * The times, easings and lengths the scripts of the components use, read from the tokens document
 * (DSG-5.10, DSG-7.1), for the parts that take them as values rather than as custom properties.
 */
import { TOKENS_DOCUMENT } from "../design_layer";

/** The value of `name` in `tree`, a group of the tokens document. */
function valueOf(tree: Readonly<Record<string, unknown>>, name: string): unknown {
  const token = tree[name];
  return typeof token === "object" && token !== null && "$value" in token
    ? token.$value
    : undefined;
}

/** The number of `value` when it is a measure in `unit`; 0 when it is not. */
function measureIn(value: unknown, unit: "ms" | "px"): number {
  if (typeof value !== "object" || value === null || !("unit" in value) || !("value" in value)) {
    return 0;
  }
  return value.unit === unit && typeof value.value === "number" ? value.value : 0;
}

/** The milliseconds of the token `<group>.<name>`. */
function milliseconds(group: "delay" | "duration", name: string): number {
  return measureIn(valueOf(TOKENS_DOCUMENT[group], name), "ms");
}

/** The CSS of the token `easing.<name>`. */
function easing(name: string): string {
  const points = valueOf(TOKENS_DOCUMENT.easing, name);
  return Array.isArray(points) ? `cubic-bezier(${points.join(", ")})` : "linear";
}

/** How long the pointer rests before a tooltip or a preview shows: `delay.rest` (DSG-6.1). */
export const REST_DELAY: number = milliseconds("delay", "rest");

/** How long after the last change an act is tried by itself: `delay.feedback` (NAV-21.7). */
export const FEEDBACK_DELAY: number = milliseconds("delay", "feedback");

/** How long the notice of an act stays: `delay.notice` (NAV-21.6). */
export const NOTICE_DELAY: number = milliseconds("delay", "notice");

/** The answer to a touch: `duration.touch` (DSG-6.3, DSG-7.1). */
export const TOUCH_DURATION: number = milliseconds("duration", "touch");

/** What opens, closes or slides: `duration.open` (DSG-7.1). */
export const OPEN_DURATION: number = milliseconds("duration", "open");

/** What goes far enough to be followed with the eyes: `duration.move` (DSG-7.1). */
export const MOVE_DURATION: number = milliseconds("duration", "move");

/** The easing of what enters: `easing.enter`. */
export const EASING_ENTER: string = easing("enter");

/** The easing of what leaves: `easing.exit`. */
export const EASING_EXIT: string = easing("exit");

/** The easing of what changes place: `easing.move`. */
export const EASING_MOVE: string = easing("move");

/** How far a dialog and a screen rise: `space.8`, in CSS px (UXQ-5.1). */
export const RISE: number = measureIn(valueOf(TOKENS_DOCUMENT.space, "8"), "px");

/** How far an offer rises: `space.16`, in CSS px (UXQ-5.1, NAV-21.17). */
export const OFFER_RISE: number = measureIn(valueOf(TOKENS_DOCUMENT.space, "16"), "px");
