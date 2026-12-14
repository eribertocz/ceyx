/**
 * When a tooltip shows (DSG-6.1): once the pointer has rested on its trigger for `delay.rest`,
 * and at once when its trigger has the focus, until Escape dismisses it; dismissed, it stays
 * hidden until its trigger has neither the pointer nor the focus. The pointer on the tooltip
 * itself counts as on its trigger, so that it can be pointed at without closing.
 */

/** Where the pointer is: away from the trigger, on it for less than `delay.rest`, or rested. */
export type Pointer = "away" | "resting" | "rested";

/** What a tooltip knows of its trigger. */
export interface TooltipPresence {
  /** Where the pointer is. */
  readonly pointer: Pointer;
  /** Whether the trigger has the focus. */
  readonly focus: boolean;
  /** Whether Escape dismissed it since the trigger last had neither the pointer nor the focus. */
  readonly dismissed: boolean;
}

/** What happens to the trigger of a tooltip; `rest` is `delay.rest` passing after `enter`. */
export type TooltipEvent = "enter" | "rest" | "leave" | "focus" | "blur" | "escape";

/** A tooltip whose trigger has neither the pointer nor the focus. */
export const HIDDEN_TOOLTIP: TooltipPresence = { pointer: "away", focus: false, dismissed: false };

/** Where the pointer is after `event`. */
function pointerAfter(pointer: Pointer, event: TooltipEvent): Pointer {
  switch (event) {
    case "enter":
      return pointer === "away" ? "resting" : pointer;
    case "rest":
      return pointer === "resting" ? "rested" : pointer;
    case "leave":
      return "away";
    default:
      return pointer;
  }
}

/** The presence of a tooltip after `event`. */
export function nextPresence(presence: TooltipPresence, event: TooltipEvent): TooltipPresence {
  const pointer = pointerAfter(presence.pointer, event);
  const focus = event === "focus" ? true : event === "blur" ? false : presence.focus;
  if (pointer === "away" && !focus) {
    return HIDDEN_TOOLTIP;
  }
  return { pointer, focus, dismissed: presence.dismissed || event === "escape" };
}

/** Whether a tooltip with `presence` is shown. */
export function isShown(presence: TooltipPresence): boolean {
  return !presence.dismissed && (presence.focus || presence.pointer === "rested");
}
