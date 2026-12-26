/**
 * How a person is written in Administration (NAV-15.4, NAV-15.6, CON-67.3): by their `name`, else
 * by their `email`, else by the `subject` of their identity; their role, or "Not signed in" when no
 * session is alive; their groups as a list of the person's language; a day in the person's formats,
 * which has no time zone.
 */
import type {
  AdminPersonDocument,
  AdminPersonalFolderDocument,
} from "../../server_client/calls/administration";
import type { PersonIdentity } from "../../server_client/calls/index";
import type { TextKey } from "../../texts";

/** A person of the area People (CON-67.3). */
export type AdminPerson = AdminPersonDocument;

/** A personal folder of the area People (CON-67.4). */
export type PersonalFolder = AdminPersonalFolderDocument;

/** What names a person: their identity, with their name and their e-mail when they are known. */
export interface NamedPerson {
  /** The identity of their identity provider. */
  readonly id: PersonIdentity;
  /** Their name. */
  readonly name?: string;
  /** Their e-mail. */
  readonly email?: string;
}

/** The text that names `person`. */
export function personText(person: NamedPerson): string {
  return person.name ?? person.email ?? person.id.subject;
}

/** What tells the identity `id` from every other. */
export function identityKey(id: PersonIdentity): string {
  return JSON.stringify([id.issuer, id.subject]);
}

/** Whether `one` and `other` are the same person. */
export function samePerson(one: PersonIdentity, other: PersonIdentity): boolean {
  return identityKey(one) === identityKey(other);
}

/** The text of each role; `unknown` for a person who has none. */
const ROLE_TEXTS: Readonly<Record<NonNullable<AdminPerson["role"]> | "unknown", TextKey>> = {
  reader: "admin.people.role.reader",
  author: "admin.people.role.author",
  administrator: "admin.people.role.administrator",
  unknown: "admin.people.role.unknown",
};

/** The text of the role of `person` (ROL-1, CON-67.3). */
export function roleText(person: AdminPerson): TextKey {
  return ROLE_TEXTS[person.role ?? "unknown"];
}

/** Writes the groups of a person as a list of `language` (ENG-3.17); nothing without groups. */
export function groupsIn(language: string): (person: AdminPerson) => string {
  const list = new Intl.ListFormat(language, { type: "conjunction" });
  return (person) => list.format(person.groups ?? []);
}

/** Writes days, dates without a time zone, short and numeric in `formats` (DSG-4.12). */
export function daysIn(formats: string): (day: string) => string {
  const date = new Intl.DateTimeFormat(formats, {
    timeZone: "UTC",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  });
  return (day) => date.format(Date.parse(day));
}

/** `text` without its case and its accents, as a search compares it. */
function plain(text: string): string {
  return text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

/** Whether the name or the e-mail of `person` contains `text`, without regard to case or accents. */
export function matchesSearch(person: NamedPerson, text: string): boolean {
  const wanted = plain(text.trim());
  return [personText(person), person.email ?? ""].some((each) => plain(each).includes(wanted));
}
