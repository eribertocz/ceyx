/**
 * Where a tooltip stands (DSG-6.1): under its trigger, at its start or at its end edge, or beside
 * it in a bar; over it when there is no room under it; and always whole in the window.
 */

/** The side of its trigger a tooltip stands at. */
export type TooltipSide = "start" | "end" | "beside";

/** A box in the window, in CSS px. */
export type Box = Pick<DOMRect, "left" | "top" | "right" | "bottom">;

/** A size, in CSS px. */
export interface Size {
  readonly width: number;
  readonly height: number;
}

/** Where a tooltip starts, in CSS px of the window. */
export interface TooltipPlace {
  readonly left: number;
  readonly top: number;
}

/** The room between a tooltip and its trigger, and the edge of the window, in CSS px. */
const ROOM = 4;

/** `value` between `least` and `most`, or `least` when there is no room between them. */
function between(value: number, least: number, most: number): number {
  return Math.max(least, Math.min(value, most));
}

/** Where a tooltip of `size` stands at `side` of `trigger`, in a window of `view`. */
export function tooltipPlace(
  trigger: Box,
  size: Size,
  view: Size,
  side: TooltipSide,
): TooltipPlace {
  const isUnder = trigger.bottom + ROOM + size.height <= view.height;
  const [left, top] =
    side === "beside"
      ? [trigger.right + ROOM * 2, (trigger.top + trigger.bottom - size.height) / 2]
      : [
          side === "start" ? trigger.left : trigger.right - size.width,
          isUnder ? trigger.bottom + ROOM : trigger.top - ROOM - size.height,
        ];
  return {
    left: between(left, ROOM, view.width - size.width - ROOM),
    top: between(top, ROOM, view.height - size.height - ROOM),
  };
}
