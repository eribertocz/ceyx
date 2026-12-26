/**
 * The person's menu of the frame (NAV-1.5): Preferences, a link to its screen (NAV-1.7); "Help",
 * a link to the help address of the configuration, absent when none is configured; and "Sign out",
 * in this order. On a screen with shortcuts "Keyboard shortcuts" stands before "Sign out"
 * (`withShortcuts`); it is absent on the others. In 0.3.0 `screen.activity`, a link to `/activity`,
 * follows Preferences (NAV-16.2, NAV-15.7).
 */
import type { Text } from "../../base_components";
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";

/** An act of the person's menu, by the value the menu hands back. */
export type PersonAct = "shortcuts" | "sign-out";

/** A link of the person's menu. */
export interface PersonLink {
  /** The address it goes to. */
  readonly href: string;
  /** The key of its text. */
  readonly text: TextKey;
  /** Its icon. */
  readonly icon: IconName;
}

/** An act of the person's menu. */
export interface PersonActItem {
  /** What names the act. */
  readonly value: PersonAct;
  /** The key of its text. */
  readonly text: TextKey;
  /** Its icon. */
  readonly icon: IconName;
  /** Whether a separator stands before it. */
  readonly separated?: boolean;
}

/** An item of the person's menu. */
export type PersonMenuItem = PersonLink | PersonActItem;

/** Preferences, the first item. */
const PREFERENCES: PersonLink = {
  href: "/preferences",
  text: "screen.preferences",
  icon: "settings-2",
};

/** A shortcut of a screen, as "Keyboard shortcuts" lists it (NAV-10.6). */
export interface ScreenShortcut {
  /** What it does. */
  readonly text: Text;
  /** Its keys, as the person set them. */
  readonly keys: string;
}

/** The act that opens the shortcuts of the screen. */
const SHORTCUTS: PersonActItem = {
  value: "shortcuts",
  text: "frame.menu.shortcuts",
  icon: "keyboard",
};

/** The items `items` with "Keyboard shortcuts" before "Sign out", the last one. */
export function withShortcuts(items: readonly PersonMenuItem[]): readonly PersonMenuItem[] {
  return [...items.slice(0, -1), SHORTCUTS, ...items.slice(-1)];
}

/** The items of the person's menu, with `help` the help address of the configuration, if any. */
export function personMenuOf(help: string | undefined): readonly PersonMenuItem[] {
  return [
    PREFERENCES,
    ...(help === undefined
      ? []
      : [{ href: help, text: "frame.menu.help", icon: "circle-question-mark" } as const]),
    { value: "sign-out", text: "frame.menu.sign_out", icon: "log-out", separated: true },
  ];
}

/**
 * The items of the person's menu of 0.3.0 (NAV-16.2): Preferences, `screen.activity`, Help when
 * `help` is configured and Sign out, in that order.
 */
export function personMenuOf030(help: string | undefined): readonly PersonMenuItem[] {
  return [
    PREFERENCES,
    { href: "/activity", text: "screen.activity", icon: "activity" },
    ...personMenuOf(help).slice(1),
  ];
}
