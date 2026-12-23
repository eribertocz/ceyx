/**
 * The bars of the frame (NAV-2.1, NAV-2.3, NAV-2.7, DSG-12.3): from 640 px a bar on the left,
 * expanded at first from 1 024 px and contracted below, and as the person chooses while the window
 * is open; under 640 px a bottom bar.
 */
import type { ScreenWidth } from "../../design_layer";
import type { BarItem, BarScreen } from "./items";
import type { PinnedState } from "./pinned.svelte";

/** Where the bar of the frame is. */
export type BarPlace = "left" | "bottom";

/** The width of the left bar: `frame.bar.collapsed` or `frame.bar.expanded` (DSG-5.10). */
export type BarWidth = "collapsed" | "expanded";

/** Where the bar is on a screen of the width `width`. */
export function barPlaceOf(width: ScreenWidth): BarPlace {
  return width === "narrow" ? "bottom" : "left";
}

/** The width of the left bar on a screen of the width `width`: the one `chosen`, if any. */
export function barWidthOf(width: ScreenWidth, chosen: BarWidth | undefined): BarWidth {
  return chosen ?? (width === "computer" || width === "wide" ? "expanded" : "collapsed");
}

/** The other width of the left bar, the one its control asks for. */
export function otherBarWidth(width: BarWidth): BarWidth {
  return width === "collapsed" ? "expanded" : "collapsed";
}

/** What the bar leads to. */
export interface BarContents {
  /** The items of the left bar. */
  readonly left: readonly BarItem[];
  /** The items of the bottom bar, before More. */
  readonly bottom: readonly BarItem[];
  /** The items of More; without any, and without a pinned item, there is no More. */
  readonly more: readonly BarItem[];
  /** The pinned items; none when nobody is signed in. */
  readonly pinned: PinnedState | undefined;
  /** The screen shown, whose item is the current one. */
  readonly current: BarScreen | undefined;
  /** The address shown, whose pinned item is the current one. */
  readonly address: string;
  /** What `common.retry` of the pinned items does. */
  readonly onRetryPinned: () => void;
}
