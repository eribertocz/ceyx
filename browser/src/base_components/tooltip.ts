/**
 * When a tooltip shows (DSG-6.1, DSG-10.3): once its trigger has held the pointer or the focus
 * for `delay.rest`, on the focus as on the pointer, until Escape or a press of its trigger, whose
 * act is then done, dismisses it; dismissed, it
 * stays hidden until its trigger has neither the pointer nor the focus. The pointer on the
 * tooltip itself counts as on its trigger, so that it can be pointed at without closing.
 */

/** What holds the trigger: nothing, the pointer, the focus, or both. */
export type Holder = "none" | "pointer" | "focus" | "both";

/** Where the tooltip is: waiting for `delay.rest`, shown after it, or dismissed. */
export type Phase = "resting" | "rested" | "dismissed";

/** What a tooltip knows of its trigger. */
export interface TooltipPresence {
  /** What holds the trigger. */
  readonly holder: Holder;
  /** Where the tooltip is. */
  readonly phase: Phase;
}

/**
 * What happens to the trigger of a tooltip; `rest` is `delay.rest` passing since the trigger
 * was first held.
 */
export type TooltipEvent = "enter" | "leave" | "focus" | "blur" | "rest" | "escape" | "press";

/** A tooltip whose trigger has neither the pointer nor the focus. */
export const HIDDEN_TOOLTIP: TooltipPresence = { holder: "none", phase: "resting" };

/** Whether the pointer and the focus hold the trigger, as two flags. */
function heldBy(holder: Holder): readonly [pointer: boolean, focus: boolean] {
  return [holder === "pointer" || holder === "both", holder === "focus" || holder === "both"];
}

/** The holder of the trigger after `event`. */
function holderAfter(holder: Holder, event: TooltipEvent): Holder {
  const [held, focused] = heldBy(holder);
  const pointer = event === "enter" ? true : event === "leave" ? false : held;
  const focus = event === "focus" ? true : event === "blur" ? false : focused;
  if (pointer && focus) {
    return "both";
  }
  return pointer ? "pointer" : focus ? "focus" : "none";
}

/** The phase after `event`, while the trigger stays held. */
function phaseAfter(phase: Phase, event: TooltipEvent): Phase {
  if (event === "escape" || event === "press") {
    return "dismissed";
  }
  return event === "rest" && phase === "resting" ? "rested" : phase;
}

/** The presence of a tooltip after `event`. */
export function nextPresence(presence: TooltipPresence, event: TooltipEvent): TooltipPresence {
  const holder = holderAfter(presence.holder, event);
  if (holder === "none") {
    return HIDDEN_TOOLTIP;
  }
  if (presence.holder === "none") {
    return { holder, phase: "resting" };
  }
  return { holder, phase: phaseAfter(presence.phase, event) };
}

/** Whether `event` makes the trigger of `presence` held from not held: `delay.rest` starts. */
export function startsRest(presence: TooltipPresence, event: TooltipEvent): boolean {
  return presence.holder === "none" && holderAfter(presence.holder, event) !== "none";
}

/** Whether a tooltip with `presence` is shown. */
export function isShown(presence: TooltipPresence): boolean {
  return presence.phase === "rested";
}
