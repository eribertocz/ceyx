/**
 * The person's menu of the frame (NAV-1.5): Preferences, a link to its screen (NAV-1.7); "Help",
 * a link to the help address of the configuration, absent when none is configured; "Keyboard
 * shortcuts", always there; and "Sign out", in this order. In 0.3.0 `screen.activity`, a link to
 * `/activity`, follows Preferences (NAV-16.2, NAV-15.7).
 */
import type { TextKey } from "../../texts";

/** An act of the person's menu, by the value the menu hands back. */
export type PersonAct = "shortcuts" | "sign-out";

/** A link of the person's menu. */
export interface PersonLink {
  /** The address it goes to. */
  readonly href: string;
  /** The key of its text. */
  readonly text: TextKey;
}

/** An act of the person's menu. */
export interface PersonActItem {
  /** What names the act. */
  readonly value: PersonAct;
  /** The key of its text. */
  readonly text: TextKey;
}

/** An item of the person's menu. */
export type PersonMenuItem = PersonLink | PersonActItem;

/** The items of the person's menu, with `help` the help address of the configuration, if any. */
export function personMenuOf(help: string | undefined): readonly PersonMenuItem[] {
  return [
    { href: "/preferences", text: "screen.preferences" },
    ...(help === undefined ? [] : [{ href: help, text: "frame.menu.help" } as const]),
    { value: "shortcuts", text: "frame.menu.shortcuts" },
    { value: "sign-out", text: "frame.menu.sign_out" },
  ];
}

/**
 * The items of the person's menu of 0.3.0 (NAV-16.2): Preferences, `screen.activity`, Help when
 * `help` is configured, Keyboard shortcuts and Sign out, in that order.
 */
export function personMenuOf030(help: string | undefined): readonly PersonMenuItem[] {
  return [
    { href: "/preferences", text: "screen.preferences" },
    { href: "/activity", text: "screen.activity" },
    ...personMenuOf(help).slice(1),
  ];
}
