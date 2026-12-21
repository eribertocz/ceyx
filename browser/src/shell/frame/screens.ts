/**
 * The screens the frame of 0.2.0 holds (NAV-1.1) and the screen each address names, as the router
 * reads it (NAV-1.7, NAV-16.1): Home is `/`, Preferences `/preferences`; the addresses of 0.3.0
 * name screens whose drawings enter with their rows; any other address names the notice screen
 * "Not found" (NAV-1.3).
 */
import { type Address, addressOf } from "../../router";

/** The screens of 0.2.0 drawn inside the frame. */
export const FRAMED_SCREENS = ["home", "preferences"] as const;

/** A screen of 0.2.0 drawn inside the frame. */
export type FramedScreen = (typeof FRAMED_SCREENS)[number];

/**
 * What an address names in the frame: a screen of 0.2.0, the notice screen "Not found", or a
 * screen of 0.3.0 not drawn yet.
 */
export type PathScreen = FramedScreen | "not-found" | "not-drawn";

/** The screen of the frame for `address`. */
export function screenOfAddress(address: Address): PathScreen {
  switch (address.screen) {
    case "home":
    case "preferences":
    case "not-found":
      return address.screen;
    default:
      return "not-drawn";
  }
}

/** The screen the address of `path` and `query` names. */
export function screenOf(path: string, query = ""): PathScreen {
  return screenOfAddress(addressOf(path, query));
}
