/**
 * The lists of the area People (NAV-15.4): the people of `GET /admin/people`, by name or by last
 * sign-in, whose names are kept for the "who" of the area Activity; and the personal folders of
 * `GET /admin/personal_folders`, unused first (CON-67.4). Each is read in pages with "Load more".
 */
import type { Sort } from "../../base_components";
import type { PeopleOrder } from "../../server_client/calls/administration";
import type { PersonIdentity, ServerCalls } from "../../server_client/calls/index";
import { PagedList } from "../folders/paged.svelte";
import type { KnownPeople } from "./known.svelte";
import { type AdminPerson, type PersonalFolder, matchesSearch, samePerson } from "./person";

/** A column of the list of people. */
export type PeopleColumn = "name" | "role" | "groups" | "last_sign_in" | "sessions";

/** The list of people in `order`, read through `calls`, whose names `known` keeps. */
export function peopleList(
  calls: ServerCalls,
  order: PeopleOrder,
  known: KnownPeople,
): PagedList<AdminPerson> {
  return new PagedList(async (after) => {
    const called = await calls.administration().people(order, after, "act");
    if (called.kind === "document") {
      known.learn(called.value.items);
    }
    return called;
  });
}

/** The list of personal folders read through `calls`. */
export function personalFolderList(calls: ServerCalls): PagedList<PersonalFolder> {
  return new PagedList((after) => calls.administration().personalFolders(after, "act"));
}

/** How the list in `order` is sorted: by name, or the latest sign-in first (CON-67.3). */
export function sortOf(order: PeopleOrder): Sort<PeopleColumn> {
  return order === "name"
    ? { column: "name", direction: "ascending" }
    : { column: "last_sign_in", direction: "descending" };
}

/** The order the header of `column` asks. */
export function orderOf(column: PeopleColumn): PeopleOrder {
  return column === "last_sign_in" ? "last_sign_in" : "name";
}

/** The people a personal folder can be given to: of `list`, but `owner`, those `text` finds. */
export function candidates(
  list: PagedList<AdminPerson>,
  owner: PersonIdentity,
  text: string,
): readonly AdminPerson[] {
  return list.items.filter(
    (person) => !samePerson(person.id, owner) && matchesSearch(person, text),
  );
}

/** Reads every page left of `list`, one after the other, until one gives nothing, as a failed one. */
export async function readEveryPage<T>(list: PagedList<T>): Promise<void> {
  while (list.after !== undefined && (await list.more()) > 0) {
    // Each turn reads one page.
  }
}
