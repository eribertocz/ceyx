/**
 * The menu of a person in the area People (NAV-15.4): their sessions; their activity, when the area
 * Activity is among those the administrator may see (ADM-3.1); and forgetting them.
 */
import type { IconName } from "../../icons";
import type { TextKey } from "../../texts";
import type { AdminPerson, PersonalFolder } from "./person";

/** An act of the menu of a person. */
export type PersonAct = "sessions" | "activity" | "forget";

/** An item of the menu. */
export interface PersonMenuItem {
  /** The act. */
  readonly value: PersonAct;
  /** Its text. */
  readonly text: TextKey;
  /** Its icon. */
  readonly icon: IconName;
  /** Whether it takes something away (DSG-12.6). */
  readonly removes?: boolean;
  /** Whether a separator stands before it. */
  readonly separated?: boolean;
}

/** The items of the menu for an administrator who may see `areas`, in their order. */
export function personMenu(areas: readonly string[]): readonly PersonMenuItem[] {
  return [
    { value: "sessions", text: "admin.people.sessions", icon: "monitor" },
    ...(areas.includes("activity")
      ? [
          {
            value: "activity" as const,
            text: "admin.people.activity" as const,
            icon: "activity" as const,
          },
        ]
      : []),
    {
      value: "forget",
      text: "admin.people.forget",
      icon: "user-x",
      removes: true,
      separated: true,
    },
  ];
}

/** What tells the row of `person` from every row of the area. */
export function personKey(person: AdminPerson): string {
  return `person ${person.person}`;
}

/** What tells the row of `folder` from every row of the area. */
export function folderKey(folder: PersonalFolder): string {
  return `folder ${folder.folder.text}`;
}

/** The acts of the menu, in their order. */
const PERSON_ACTS: readonly PersonAct[] = ["sessions", "activity", "forget"];

/** Calls `then` with the act `value` names; nothing for another value. */
export function whenPersonAct(value: string, then: (act: PersonAct) => void): void {
  PERSON_ACTS.filter((act) => act === value).forEach(then);
}
