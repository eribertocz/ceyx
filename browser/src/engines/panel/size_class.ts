/**
 * The size class of a panel (LAY-1.12), from its own box and not from the screen: the highest one
 * whose width and height it reaches. The bounds are the tokens `size-class` (DSG-5.10).
 */
import { TOKENS_DOCUMENT } from "../../design_layer";

/** The size classes, the highest first. */
export const SIZE_CLASSES = ["large", "medium", "small", "very_small"] as const;

/** A size class of LAY-1.12. */
export type SizeClass = (typeof SIZE_CLASSES)[number];

/** A box, in CSS px. */
export interface Box {
  readonly width: number;
  readonly height: number;
}

/** Whether `one` and `other` are of one size: a panel that did not change is not measured again. */
export function isSameBox(one: Box, other: Box): boolean {
  return one.width === other.width && one.height === other.height;
}

/** The number of `side` of the token `size-class.<name>`; out of reach when there is none. */
function boundOf(name: string, side: "width" | "height"): number {
  const group: unknown = TOKENS_DOCUMENT["size-class"][name];
  const token: unknown = typeof group === "object" && group !== null && Reflect.get(group, side);
  const measure: unknown =
    typeof token === "object" && token !== null && Reflect.get(token, "$value");
  const value: unknown =
    typeof measure === "object" && measure !== null && Reflect.get(measure, "value");
  return typeof value === "number" ? value : Infinity;
}

/** The least box of each class that has one. */
const BOUNDS: readonly (Box & { readonly name: SizeClass })[] = SIZE_CLASSES.slice(0, -1).map(
  (name) => ({ name, width: boundOf(name, "width"), height: boundOf(name, "height") }),
);

/** The size class of a panel of `box`. */
export function sizeClassOf({ width, height }: Box): SizeClass {
  const reached = BOUNDS.find((bound) => width >= bound.width && height >= bound.height);
  return reached?.name ?? "very_small";
}

/** The room a panel gives its figures. */
export interface Room {
  /** Its box, in CSS px. */
  readonly box: Box;
  /** The box of the whole panel, with its border and the line of its state. */
  readonly whole: Box;
  /** The size class of the whole panel. */
  readonly sizeClass: SizeClass;
  /** Whether a new answer is awaited, and the figures are the ones before (DSG-6.2). */
  readonly isDimmed: boolean;
  /** Whether the figures are of the moment of the dashboard; one that is not says its own. */
  readonly isCurrent: boolean;
}
