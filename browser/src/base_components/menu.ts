/**
 * What a Menu holds (DSG-10.3): acts, which the screen does, and links, which go to an address.
 */
import type { IconName } from "../icons";
import type { Shown, Text } from "./texts";

/** An act of the menu. */
export interface MenuAct {
  /** What names the act to the code. */
  readonly value: string;
  /** Its text, a verb. */
  readonly text: Text;
  /** Whether it cannot be done now. */
  readonly disabled?: boolean;
  /** Why it cannot be done now, its tooltip while it is disabled. */
  readonly why?: Text;
  /** Whether a separator stands before it. */
  readonly separated?: boolean;
  /** The icon before its text. */
  readonly icon?: IconName;
  /** Whether it takes something away (DSG-12.6). */
  readonly removes?: boolean;
}

/** A link of the menu, which goes to an address and does no act. */
export interface MenuLink {
  /** The address it goes to. */
  readonly href: string;
  /** Its text, which names where it goes: of the catalog, or content such as a name (NAV-16.2). */
  readonly text: Shown;
  /** The icon before its text. */
  readonly icon?: IconName;
}

/** An act or a link of the menu. */
export type MenuEntry = MenuAct | MenuLink;

/** What names `entry` in its menu: the value of an act, the address of a link. */
export function menuValueOf(entry: MenuEntry): string {
  return "href" in entry ? entry.href : entry.value;
}

/** What names the first entry of `entries` that can be chosen; none when none can. */
export function firstMenuValue(entries: readonly MenuEntry[]): string | null {
  const first = entries.find((entry) => "href" in entry || entry.disabled !== true);
  return first === undefined ? null : menuValueOf(first);
}
