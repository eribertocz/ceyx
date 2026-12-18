/**
 * The bars of the frame of 0.2.0 (NAV-2.1, NAV-2.3, NAV-2.7): from 640 px a bar on the left,
 * collapsed or expanded on request; under 640 px a bottom bar. In 0.2.0 both hold Home alone,
 * and More is absent while it would be empty.
 */
import type { ScreenWidth } from "../../design_layer";
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";

/** Where the bar of the frame is. */
export type BarPlace = "left" | "bottom";

/** The width of the left bar: `frame.bar.collapsed` or `frame.bar.expanded` (DSG-5.10). */
export type BarWidth = "collapsed" | "expanded";

/** An item of the bars: a link to a screen. */
export interface BarItem {
  /** The address of its screen. */
  readonly href: string;
  /** The key of its text, the name of its screen. */
  readonly text: TextKey;
  /** Its icon. */
  readonly icon: IconName;
}

/** The items of the bars of 0.2.0: Home alone (NAV-2.7). */
export const BAR_ITEMS: readonly BarItem[] = [{ href: "/", text: "screen.home", icon: "house" }];

/** Where the bar is on a screen of the width `width`. */
export function barPlaceOf(width: ScreenWidth): BarPlace {
  return width === "narrow" ? "bottom" : "left";
}

/** The other width of the left bar, the one its control asks for. */
export function otherBarWidth(width: BarWidth): BarWidth {
  return width === "collapsed" ? "expanded" : "collapsed";
}
