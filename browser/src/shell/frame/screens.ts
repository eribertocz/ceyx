/**
 * The screens the frame of 0.2.0 holds (NAV-1.1) and the screen each path names (NAV-1.7): Home
 * is `/`, Preferences `/preferences`, and any other path the notice screen "Not found".
 */

/** The screens of 0.2.0 drawn inside the frame. */
export const FRAMED_SCREENS = ["home", "preferences"] as const;

/** A screen of 0.2.0 drawn inside the frame. */
export type FramedScreen = (typeof FRAMED_SCREENS)[number];

/** What a path names: a screen of the frame, or the notice screen "Not found". */
export type PathScreen = FramedScreen | "not-found";

/** The path of each screen of the frame (NAV-1.7). */
const PATHS: Readonly<Record<FramedScreen, string>> = {
  home: "/",
  preferences: "/preferences",
};

/** The screen the path `path` (without query or fragment) names. */
export function screenOf(path: string): PathScreen {
  return FRAMED_SCREENS.find((screen) => PATHS[screen] === path) ?? "not-found";
}
